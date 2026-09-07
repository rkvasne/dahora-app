#[cfg(windows)]
pub fn start_clipboard_listener(
    app_handle: tauri::AppHandle,
    state: crate::state::SharedAppState,
) {
    use std::thread;
    use std::time::Duration;
    use tauri_plugin_clipboard_manager::ClipboardExt;
    use windows::core::w;
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::System::DataExchange::{
        AddClipboardFormatListener, RemoveClipboardFormatListener,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, RegisterClassW,
        TranslateMessage, HWND_MESSAGE, MSG, WINDOW_EX_STYLE, WINDOW_STYLE, WM_CLIPBOARDUPDATE,
        WNDCLASSW,
    };

    thread::spawn(move || {
        unsafe extern "system" fn wnd_proc(
            hwnd: HWND,
            msg: u32,
            wparam: WPARAM,
            lparam: LPARAM,
        ) -> LRESULT {
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }

        unsafe {
            let class_name = w!("DahoraClipboardListenerClass");
            let wnd_class = WNDCLASSW {
                lpfnWndProc: Some(wnd_proc),
                lpszClassName: class_name,
                ..Default::default()
            };

            let _ = RegisterClassW(&wnd_class);

            let hwnd = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                class_name,
                w!("DahoraClipboardListenerWindow"),
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                None,
                None,
                None,
            );

            if hwnd.is_err() {
                eprintln!("[ClipboardListener] Failed to create message window");
                return;
            }

            let hwnd = hwnd.unwrap();
            if let Err(e) = AddClipboardFormatListener(hwnd) {
                eprintln!("[ClipboardListener] AddClipboardFormatListener failed: {e}");
                return;
            }

            let mut msg = MSG::default();
            while GetMessageW(&mut msg, HWND(std::ptr::null_mut()), 0, 0).into() {
                if msg.message == WM_CLIPBOARDUPDATE {
                    // Pausa breve para garantir que o processo que escreveu no clipboard já terminou de gravar
                    thread::sleep(Duration::from_millis(30));

                    if !state.is_paused() {
                        if let Ok(text) = app_handle.clipboard().read_text() {
                            let trimmed = text.trim();
                            if !trimmed.is_empty() && !state.is_own_content(&text) {
                                let now = chrono::Local::now()
                                    .format("%Y-%m-%d %H:%M:%S")
                                    .to_string();
                                state.add_history_item(text, now);
                            }
                        }
                    }
                }

                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            let _ = RemoveClipboardFormatListener(hwnd);
        }
    });
}

#[cfg(not(windows))]
pub fn start_clipboard_listener(
    _app_handle: tauri::AppHandle,
    _state: crate::state::SharedAppState,
) {
}
