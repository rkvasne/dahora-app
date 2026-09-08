# Estado do Projeto — dahora-app

### 2026-09-08 — Sincronização com Hub v0.12.1 e Release v0.3.1
- **Versão:** v0.3.1
- Sincronização do satélite com governança e DNA do Hub Central v0.12.1 (`.agent/hub-channel.json`).
- Criação e ativação de hooks Husky (`.husky/pre-commit`) e Lint-staged (`.lintstagedrc.cjs`).
- Ajuste de scripts multiplataforma em `package.json` (`test:rust` com `cmd /c` no Windows) e isenções ativas em `.agent/local-exceptions.json`.
- Geração de `GEMINI.md` e saneamento de codificação em `AGENTS.md`.
- Suíte completa de testes verificada com 100% de sucesso (Python 273/273, Rust 3/3).
