#[cfg(windows)]
pub fn simulate_paste() -> Result<(), String> {
    use std::thread::sleep;
    use std::time::Duration;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP,
        VIRTUAL_KEY, VK_CONTROL, VK_SHIFT, VK_V,
    };

    fn make_key_input(vk: VIRTUAL_KEY, keyup: bool) -> INPUT {
        let flags = if keyup { KEYEVENTF_KEYUP } else { Default::default() };
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: vk,
                    wScan: 0,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        }
    }

    unsafe {
        // Se Shift estiver pressionado fisicamente, soltamos temporariamente
        let shift_pressed = (GetAsyncKeyState(VK_SHIFT.0 as i32) as u16 & 0x8000) != 0;
        if shift_pressed {
            let release_shift = [make_key_input(VK_SHIFT, true)];
            SendInput(&release_shift, std::mem::size_of::<INPUT>() as i32);
            sleep(Duration::from_millis(15));
        }

        // Envia Ctrl+V
        let inputs = [
            make_key_input(VK_CONTROL, false),
            make_key_input(VK_V, false),
            make_key_input(VK_V, true),
            make_key_input(VK_CONTROL, true),
        ];

        let sent = SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
        if sent != inputs.len() as u32 {
            return Err("SendInput did not send all events".to_string());
        }
    }

    Ok(())
}

#[cfg(not(windows))]
pub fn simulate_paste() -> Result<(), String> {
    Err("simulate_paste only supported on Windows".to_string())
}
