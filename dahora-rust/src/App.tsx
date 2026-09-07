import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  Clock,
  Keyboard,
  History,
  Info,
  Minus,
  X,
  Copy,
  Check,
  Plus,
  Trash2,
  Shield,
  Zap,
  HardDrive,
} from "lucide-react";
import "./App.css";

interface CustomShortcut {
  id: number;
  hotkey: string;
  prefix: string;
  enabled: boolean;
  description: string;
}

interface Settings {
  prefix: string;
  hotkey_copy_datetime: string;
  hotkey_search_history: string;
  hotkey_refresh_menu: string;
  max_history_items: number;
  clipboard_monitor_interval: number;
  clipboard_idle_threshold: number;
  datetime_format: string;
  bracket_open: string;
  bracket_close: string;
  custom_shortcuts: CustomShortcut[];
  default_shortcut_id: number | null;
  notification_duration: number;
  notification_enabled: boolean;
  separator: string;
}

interface HistoryItem {
  text: string;
  timestamp: string;
}

export default function App() {
  const [activeTab, setActiveTab] = useState<"general" | "shortcuts" | "history" | "about">("general");
  const [settings, setSettings] = useState<Settings | null>(null);
  const [history, setHistory] = useState<HistoryItem[]>([]);
  const [searchFilter, setSearchFilter] = useState("");
  const [copiedId, setCopiedId] = useState<string | null>(null);
  const [saveStatus, setSaveStatus] = useState<string | null>(null);
  const [showAddShortcut, setShowAddShortcut] = useState(false);
  const [newShortcut, setNewShortcut] = useState<CustomShortcut>({
    id: Date.now(),
    hotkey: "ctrl+shift+",
    prefix: "",
    enabled: true,
    description: "",
  });

  // Carrega settings e histórico inicial
  useEffect(() => {
    loadSettings();
    loadHistory();

    const unlisten = listen<string>("open-tab", (event) => {
      const tab = event.payload as "general" | "shortcuts" | "history" | "about";
      if (["general", "shortcuts", "history", "about"].includes(tab)) {
        setActiveTab(tab);
      }
    });

    return () => {
      unlisten.then((fn) => fn());
    };
  }, []);

  // Recarrega histórico ao alternar para a aba de histórico
  useEffect(() => {
    if (activeTab === "history") {
      loadHistory();
    }
  }, [activeTab]);

  const loadSettings = async () => {
    try {
      const data = await invoke<Settings>("get_settings");
      setSettings(data);
    } catch (err) {
      console.error("Erro ao carregar settings:", err);
    }
  };

  const loadHistory = async () => {
    try {
      const data = await invoke<HistoryItem[]>("get_history");
      setHistory(data.reverse()); // Mais recentes primeiro
    } catch (err) {
      console.error("Erro ao carregar histórico:", err);
    }
  };

  const handleSaveSettings = async (updated: Settings) => {
    setSettings(updated);
    try {
      await invoke("update_settings", { newSettings: updated });
      setSaveStatus("Salvo!");
      setTimeout(() => setSaveStatus(null), 1500);
    } catch (err) {
      console.error("Erro ao salvar settings:", err);
    }
  };

  const handleCopyHistory = async (text: string) => {
    try {
      await invoke("copy_history_item", { text });
      setCopiedId(text);
      setTimeout(() => setCopiedId(null), 1200);
    } catch (err) {
      console.error("Erro ao copiar item:", err);
    }
  };

  const handleClearHistory = async () => {
    if (window.confirm("Deseja realmente limpar todo o histórico local?")) {
      try {
        await invoke("clear_history");
        setHistory([]);
      } catch (err) {
        console.error("Erro ao limpar histórico:", err);
      }
    }
  };

  const handleTestInsert = async () => {
    try {
      await invoke("insert_timestamp", { prefix: null });
    } catch (err) {
      console.error("Erro ao disparar timestamp:", err);
    }
  };

  const handleClose = async () => {
    try {
      await invoke("hide_window");
    } catch (err) {
      console.error(err);
    }
  };

  // Cálculo de preview dinâmico no frontend
  const computePreview = () => {
    if (!settings) return "[07.09.2026-14:30]";
    const now = new Date();
    const pad = (n: number) => n.toString().padStart(2, "0");
    const d = pad(now.getDate());
    const m = pad(now.getMonth() + 1);
    const y = now.getFullYear();
    const h = pad(now.getHours());
    const min = pad(now.getMinutes());

    let formatted = settings.datetime_format
      .replace("%d", d)
      .replace("%m", m)
      .replace("%Y", y.toString())
      .replace("%H", h)
      .replace("%M", min)
      .replace("%S", pad(now.getSeconds()));

    const prefix = settings.prefix.trim();
    const sep = settings.separator || "-";
    const open = settings.bracket_open || "[";
    const close = settings.bracket_close || "]";

    return prefix
      ? `${open}${prefix}${sep}${formatted}${close}`
      : `${open}${formatted}${close}`;
  };

  const filteredHistory = history.filter((item) =>
    item.text.toLowerCase().includes(searchFilter.toLowerCase())
  );

  return (
    <div className="window-shell">
      {/* Titlebar nativa estilizada */}
      <div className="titlebar" data-tauri-drag-region>
        <div className="titlebar-drag-region" data-tauri-drag-region>
          <div className="app-brand" data-tauri-drag-region>
            <Clock size={16} color="#06b6d4" />
            <span>Dahora App</span>
            <span className="app-badge">Rust Edition</span>
          </div>
        </div>
        <div className="titlebar-controls">
          {saveStatus && <span style={{ fontSize: "11px", color: "#10b981", marginRight: "8px" }}>{saveStatus}</span>}
          <button className="titlebar-btn" onClick={handleClose} title="Minimizar para bandeja">
            <Minus size={14} />
          </button>
          <button className="titlebar-btn close" onClick={handleClose} title="Fechar para bandeja">
            <X size={14} />
          </button>
        </div>
      </div>

      {/* Corpo principal */}
      <div className="app-body">
        {/* Barra lateral de navegação */}
        <div className="sidebar">
          <button
            className={`nav-item ${activeTab === "general" ? "active" : ""}`}
            onClick={() => setActiveTab("general")}
          >
            <Clock size={15} />
            <span>Geral</span>
          </button>
          <button
            className={`nav-item ${activeTab === "shortcuts" ? "active" : ""}`}
            onClick={() => setActiveTab("shortcuts")}
          >
            <Keyboard size={15} />
            <span>Atalhos</span>
          </button>
          <button
            className={`nav-item ${activeTab === "history" ? "active" : ""}`}
            onClick={() => setActiveTab("history")}
          >
            <History size={15} />
            <span>Histórico</span>
          </button>
          <button
            className={`nav-item ${activeTab === "about" ? "active" : ""}`}
            onClick={() => setActiveTab("about")}
          >
            <Info size={15} />
            <span>Sobre</span>
          </button>

          <div className="sidebar-footer">
            <button className="btn-secondary" style={{ width: "100%", justifyContent: "center" }} onClick={handleTestInsert}>
              <Zap size={13} color="#06b6d4" />
              <span>Testar Inserir</span>
            </button>
          </div>
        </div>

        {/* Área de conteúdo */}
        <div className="content-area">
          {/* Banner de Preview em Tempo Real */}
          <div className="preview-banner">
            <div className="preview-inner">
              <div>
                <div className="preview-label">Preview em Tempo Real</div>
                <div className="preview-value">{computePreview()}</div>
              </div>
              <button className="preview-action-btn" onClick={() => handleCopyHistory(computePreview())}>
                <Copy size={13} />
                <span>Copiar</span>
              </button>
            </div>
          </div>

          {/* TAB 1: GERAL */}
          {activeTab === "general" && settings && (
            <div className="settings-section">
              <div className="section-title">Formatação de Data e Hora</div>
              <div className="settings-card">
                <div className="form-group">
                  <label className="form-label">Máscara de Data/Hora (strftime)</label>
                  <input
                    type="text"
                    className="text-input"
                    value={settings.datetime_format}
                    onChange={(e) =>
                      handleSaveSettings({ ...settings, datetime_format: e.target.value })
                    }
                  />
                  <div className="format-presets">
                    <button
                      className="preset-chip"
                      onClick={() => handleSaveSettings({ ...settings, datetime_format: "%d.%m.%Y-%H:%M" })}
                    >
                      Padrão (%d.%m.%Y-%H:%M)
                    </button>
                    <button
                      className="preset-chip"
                      onClick={() => handleSaveSettings({ ...settings, datetime_format: "%Y-%m-%d %H:%M:%S" })}
                    >
                      ISO 8601
                    </button>
                    <button
                      className="preset-chip"
                      onClick={() => handleSaveSettings({ ...settings, datetime_format: "%d/%m/%Y %H:%M" })}
                    >
                      BR (%d/%m/%Y)
                    </button>
                  </div>
                </div>

                <div className="form-row">
                  <div className="form-group" style={{ flex: 1 }}>
                    <label className="form-label">Prefixo Padrão</label>
                    <input
                      type="text"
                      className="text-input"
                      placeholder="Ex: LOG, TASK"
                      value={settings.prefix}
                      onChange={(e) => handleSaveSettings({ ...settings, prefix: e.target.value })}
                    />
                  </div>
                  <div className="form-group" style={{ width: "90px" }}>
                    <label className="form-label">Separador</label>
                    <input
                      type="text"
                      className="text-input"
                      value={settings.separator}
                      onChange={(e) => handleSaveSettings({ ...settings, separator: e.target.value })}
                    />
                  </div>
                </div>

                <div className="form-row">
                  <div className="form-group" style={{ flex: 1 }}>
                    <label className="form-label">Delimitadores</label>
                    <div style={{ display: "flex", gap: "8px" }}>
                      <input
                        type="text"
                        className="text-input"
                        style={{ width: "50px", textAlign: "center" }}
                        value={settings.bracket_open}
                        onChange={(e) => handleSaveSettings({ ...settings, bracket_open: e.target.value })}
                      />
                      <input
                        type="text"
                        className="text-input"
                        style={{ width: "50px", textAlign: "center" }}
                        value={settings.bracket_close}
                        onChange={(e) => handleSaveSettings({ ...settings, bracket_close: e.target.value })}
                      />
                    </div>
                  </div>
                </div>
              </div>

              <div className="section-title">Notificações do Windows</div>
              <div className="settings-card">
                <div className="form-row">
                  <div>
                    <div className="form-label">Exibir Alerta ao Inserir</div>
                    <div className="form-desc">Mostra toast nativo informando que o timestamp foi colado</div>
                  </div>
                  <label className="switch">
                    <input
                      type="checkbox"
                      checked={settings.notification_enabled}
                      onChange={(e) =>
                        handleSaveSettings({ ...settings, notification_enabled: e.target.checked })
                      }
                    />
                    <span className="slider-round"></span>
                  </label>
                </div>
              </div>
            </div>
          )}

          {/* TAB 2: ATALHOS */}
          {activeTab === "shortcuts" && settings && (
            <div className="settings-section">
              <div className="section-title">Atalhos Globais do Sistema</div>
              <div className="settings-card">
                <div className="form-row">
                  <div>
                    <div className="form-label">Colar Timestamp no Cursor</div>
                    <div className="form-desc">Atalho padrão para inserção rápida</div>
                  </div>
                  <span className="kbd-tag">{settings.hotkey_copy_datetime.toUpperCase()}</span>
                </div>
                <div className="form-row">
                  <div>
                    <div className="form-label">Abrir Busca no Histórico</div>
                    <div className="form-desc">Filtro rápido dos últimos textos copiados</div>
                  </div>
                  <span className="kbd-tag">{settings.hotkey_search_history.toUpperCase()}</span>
                </div>
              </div>

              <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
                <div className="section-title">Atalhos Personalizados</div>
                <button className="btn-secondary" onClick={() => setShowAddShortcut(true)}>
                  <Plus size={13} />
                  <span>Novo Atalho</span>
                </button>
              </div>

              {settings.custom_shortcuts.length === 0 ? (
                <div className="settings-card" style={{ textAlign: "center", color: "var(--text-muted)", fontSize: "13px" }}>
                  Nenhum atalho personalizado cadastrado ainda.
                </div>
              ) : (
                settings.custom_shortcuts.map((sc) => (
                  <div key={sc.id} className="settings-card" style={{ padding: "12px 14px" }}>
                    <div className="form-row">
                      <div style={{ display: "flex", alignItems: "center", gap: "10px" }}>
                        <span className="kbd-tag">{sc.hotkey.toUpperCase()}</span>
                        <div>
                          <div style={{ fontWeight: 600, fontSize: "13px" }}>
                            Prefixo: <span style={{ color: "#38bdf8" }}>{sc.prefix || "(nenhum)"}</span>
                          </div>
                          {sc.description && <div className="form-desc">{sc.description}</div>}
                        </div>
                      </div>
                      <div style={{ display: "flex", alignItems: "center", gap: "10px" }}>
                        <label className="switch">
                          <input
                            type="checkbox"
                            checked={sc.enabled}
                            onChange={(e) => {
                              const updatedList = settings.custom_shortcuts.map((item) =>
                                item.id === sc.id ? { ...item, enabled: e.target.checked } : item
                              );
                              handleSaveSettings({ ...settings, custom_shortcuts: updatedList });
                            }}
                          />
                          <span className="slider-round"></span>
                        </label>
                        <button
                          className="btn-danger"
                          style={{ padding: "4px 8px" }}
                          onClick={() => {
                            const updatedList = settings.custom_shortcuts.filter((item) => item.id !== sc.id);
                            handleSaveSettings({ ...settings, custom_shortcuts: updatedList });
                          }}
                        >
                          <Trash2 size={13} />
                        </button>
                      </div>
                    </div>
                  </div>
                ))
              )}

              {/* Modal inline simples para adicionar atalho */}
              {showAddShortcut && (
                <div className="settings-card" style={{ border: "1px solid var(--accent-blue)" }}>
                  <div style={{ fontWeight: 600, fontSize: "13px", color: "var(--accent-cyan)" }}>
                    Adicionar Novo Atalho
                  </div>
                  <div className="form-row">
                    <div className="form-group" style={{ flex: 1 }}>
                      <label className="form-label">Atalho (ex: ctrl+shift+1)</label>
                      <input
                        type="text"
                        className="text-input"
                        value={newShortcut.hotkey}
                        onChange={(e) => setNewShortcut({ ...newShortcut, hotkey: e.target.value })}
                      />
                    </div>
                    <div className="form-group" style={{ flex: 1 }}>
                      <label className="form-label">Prefixo (ex: URGENTE)</label>
                      <input
                        type="text"
                        className="text-input"
                        value={newShortcut.prefix}
                        onChange={(e) => setNewShortcut({ ...newShortcut, prefix: e.target.value })}
                      />
                    </div>
                  </div>
                  <div style={{ display: "flex", justifyContent: "flex-end", gap: "8px" }}>
                    <button className="btn-secondary" onClick={() => setShowAddShortcut(false)}>
                      Cancelar
                    </button>
                    <button
                      className="btn-primary"
                      onClick={() => {
                        if (!newShortcut.hotkey.trim()) return;
                        const updated = [
                          ...settings.custom_shortcuts,
                          { ...newShortcut, id: Date.now() },
                        ];
                        handleSaveSettings({ ...settings, custom_shortcuts: updated });
                        setShowAddShortcut(false);
                      }}
                    >
                      Salvar Atalho
                    </button>
                  </div>
                </div>
              )}
            </div>
          )}

          {/* TAB 3: HISTÓRICO */}
          {activeTab === "history" && (
            <div className="settings-section">
              <div style={{ display: "flex", gap: "10px" }}>
                <input
                  type="text"
                  className="text-input"
                  style={{ flex: 1 }}
                  placeholder="Pesquisar textos capturados no clipboard..."
                  value={searchFilter}
                  onChange={(e) => setSearchFilter(e.target.value)}
                  autoFocus
                />
                <button className="btn-danger" onClick={handleClearHistory} title="Limpar histórico">
                  Limpar
                </button>
              </div>

              <div className="history-list">
                {filteredHistory.length === 0 ? (
                  <div className="settings-card" style={{ textAlign: "center", color: "var(--text-muted)", fontSize: "13px" }}>
                    {searchFilter ? "Nenhum resultado encontrado." : "Histórico de clipboard vazio."}
                  </div>
                ) : (
                  filteredHistory.slice(0, 50).map((item, idx) => (
                    <div key={idx} className="history-item">
                      <div>
                        <div className="history-text" title={item.text}>
                          {item.text}
                        </div>
                        <div className="history-meta">
                          <span>{item.timestamp}</span>
                        </div>
                      </div>
                      <button className="btn-secondary" onClick={() => handleCopyHistory(item.text)}>
                        {copiedId === item.text ? <Check size={13} color="#10b981" /> : <Copy size={13} />}
                        <span>{copiedId === item.text ? "Copiado" : "Copiar"}</span>
                      </button>
                    </div>
                  ))
                )}
              </div>
            </div>
          )}

          {/* TAB 4: SOBRE */}
          {activeTab === "about" && (
            <div className="settings-section">
              <div className="section-title">Sobre o Dahora App</div>
              <div className="settings-card">
                <div style={{ display: "flex", alignItems: "center", gap: "12px" }}>
                  <div
                    style={{
                      width: "44px",
                      height: "44px",
                      borderRadius: "10px",
                      background: "var(--accent-gradient)",
                      display: "flex",
                      alignItems: "center",
                      justifyContent: "center",
                    }}
                  >
                    <Clock size={24} color="white" />
                  </div>
                  <div>
                    <div style={{ fontWeight: 700, fontSize: "16px" }}>Dahora App (Rust Native)</div>
                    <div style={{ fontSize: "12px", color: "var(--text-muted)" }}>
                      Versão 0.3.0 • Tauri v2 • 100% Offline
                    </div>
                  </div>
                </div>
                <p style={{ fontSize: "12.5px", color: "var(--text-secondary)", lineHeight: 1.5 }}>
                  Utilitário ultra-leve para Windows 10/11 projetado para acelerar o registro de timestamps
                  sem perda de foco, mantendo o clipboard preservado e histórico local totalmente criptografado.
                </p>
              </div>

              <div className="section-title">Ganhos de Performance (Rust vs Python)</div>
              <div className="metric-grid">
                <div className="metric-card">
                  <HardDrive size={18} color="#06b6d4" style={{ margin: "0 auto" }} />
                  <div className="metric-val">~25 MB</div>
                  <div className="metric-lbl">RAM em Execução</div>
                </div>
                <div className="metric-card">
                  <Zap size={18} color="#3b82f6" style={{ margin: "0 auto" }} />
                  <div className="metric-val">0.0%</div>
                  <div className="metric-lbl">CPU em Repouso</div>
                </div>
                <div className="metric-card">
                  <Shield size={18} color="#8b5cf6" style={{ margin: "0 auto" }} />
                  <div className="metric-val">DPAPI</div>
                  <div className="metric-lbl">Criptografia Local</div>
                </div>
              </div>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
