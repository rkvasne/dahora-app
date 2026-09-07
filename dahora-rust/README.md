# Dahora App — Edição Rust (Tauri v2 + React/TypeScript)

Versão nativa, rápida e ultra-leve do **Dahora App**, utilitário para Windows 10/11 voltado à inserção automática de timestamps com preservação de clipboard e histórico criptografado localmente.

---

## 🚀 Destaques de Performance

- **Binário Compacto:** Executável release de apenas **5.1 MB** (vs 60–80 MB no empacotamento Python).
- **Baixo Consumo de Memória:** **~20–28 MB** de RAM em execução.
- **CPU em Repouso:** **0.0%** em idle via Win32 `AddClipboardFormatListener` (orientado a eventos, sem polling contínuo).
- **Colagem Automática Confiável:** Win32 `SendInput` com desativação preventiva de teclas modificadoras (`Shift`) para evitar conflitos de atalho.
- **Criptografia DPAPI:** 100% retrocompatível com a versão Python (utiliza entropia `b"DahoraApp-clipboard-history-v1"` em `%APPDATA%\DahoraApp`).

---

## 🛠️ Comandos de Desenvolvimento

No diretório `dahora-rust`:

```powershell
# Instalar dependências do frontend
npm install

# Executar em modo de desenvolvimento (Live Reload)
npm run tauri dev

# Compilar apenas o frontend (React + TypeScript)
npm run build

# Executar testes unitários do backend Rust
cd src-tauri
cargo test

# Compilar executável release otimizado
cargo build --release
```

O binário de produção é gerado em:
`src-tauri/target/release/dahora-rust.exe`
