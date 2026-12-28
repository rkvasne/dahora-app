# Estado do Projeto — dahora-app

### 2026-12-28 — Piso Node 22, Padronização `.venv` e Sync Hub v0.14.6

- **Versão:** v0.3.1 (Unreleased em preparo)
- Concluído o lote do piso Node 22 (decisão 46 do Hub): `engines.node` elevado para `>=22.0.0` e repin do Hub registrado em `.agent/hub-channel.json` (`3e96a8ed`, commit `7f0d6ae`).
- Criado `scripts/run-python.mjs` (resolvendo `.venv` pela raiz do projeto via `import.meta.dirname`, com fallback para `py`/`python3`) e padronizados os 6 scripts `*:python` em `package.json`.
- Sincronizado satélite com Hub v0.14.6: `AGENTS.md` e `GEMINI.md` migrados para o modelo curto (< 24 KB), gate `hub:pre-commit-security` injetado em `.husky/pre-commit`, script `findings:check` adicionado (`doctor:satellite` 37/37 OK).
- Pendência registrada em `.agent/memory/NODE22-LOTE-2026-11-28.md` encerrada; suíte validada (Python 273/273, Rust 3/3, `flake8`/`mypy` 0 erros, `check:runtime` OK).

### 2026-09-08 — Sincronização com Hub v0.12.1 e Release v0.3.1

- **Versão:** v0.3.1
- Sincronização do satélite com governança e DNA do Hub Central v0.12.1 (`.agent/hub-channel.json`).
- Criação e ativação de hooks Husky (`.husky/pre-commit`) e Lint-staged (`.lintstagedrc.cjs`).
- Ajuste de scripts multiplataforma em `package.json` (`test:rust` com `cmd /c` no Windows) e isenções ativas em `.agent/local-exceptions.json`.
- Geração de `GEMINI.md` e saneamento de codificação em `AGENTS.md`.
- Suíte completa de testes verificada com 100% de sucesso (Python 273/273, Rust 3/3).
