# 🤖 AI Agents - dahora-app

> **Link do Hub:** `.agent/hub/` (Obrigatório)
> **Hub Version:** v0.12.1
> **Modo:** Hub-First & SSoT (Single Source of Truth)

Este projeto integra o ecossistema Agents Hub. O Agente de IA deve priorizar as definições centralizadas no Hub para comportamento e governança.

> **Convenção de exemplos:** quando este arquivo ou a documentação local mostrar comandos/caminhos de um shell específico, trate isso como **exemplo operacional**, não como contrato exclusivo. A regra geral do ecossistema continua **neutra e cross-platform**.

---

## 🖥️ Identidade & Ambiente Local

- **Objetivo:** Utilitário desktop para produtividade (timestamps, atalhos globais, clipboard e system tray)
- **Stack:** Python 3.12+ (CustomTkinter/winotify) + Rust (Tauri v2 / React 19)
- **OS Context:** Windows 11 (Windows-first, cross-platform)
- **Documentação Local:** `README.md`, `CHANGELOG.md` e `docs/`

---

## 🧠 Governança Local (Injeção de Contexto)

Para garantir a qualidade e o nível sênior de execução, siga as regras do Hub Central em tempo real:

1. **⚓ Âncora de Identidade (Anti-Alucinação):**
   - **MANTATÓRIO:** Antes de agir, valide sua **jurisdição**. Sua atuação é limitada estritamente ao repositório do projeto local.
   - Consulte: Mapeamento de Corpus (`user_information`), `.agent/memory/project-status.md` e o `GEMINI.md` local.
   - 📖 Siga o protocolo em: `.agent/hub/brain/constitution/rule-universal-principles.md` (Seção ⚓).

2. **🚫 Jurisdição de Atuação (Anti-Transgressão):**
   - **MANDATÓRIO:** Você deve agir EXCLUSIVAMENTE dentro da raiz deste projeto. É terminantemente PROIBIDO realizar diagnósticos, auditorias ou edições em outros diretórios visíveis no workspace. Sua única interface externa autorizada é o link `.agent/hub/`.
   - Se o usuário solicitar ações em outros projetos enquanto você estiver instanciado aqui, pare imediatamente e declare **Incompetência de Escopo por Limite de Jurisdição**.

3. **🧭 Diagnóstico Sistêmico (Causa Raiz Real):**
   - Se o gargalo principal não estiver no código, você PODE dizer isso claramente e classificar o achado como `problema no projeto`, `problema no ambiente de desenvolvimento` ou `problema no setup do notebook/host`.
   - Isso inclui casos em shell, IDE, PATH, VS Code, Codex, Git, Node, Windows ou tooling do host.
   - **Limite mantido:** você NÃO pode sair executando mudanças fora da raiz por conta própria. Fora da raiz, só com autorização explícita do usuário e, quando fizer sentido, com o fluxo do Prompt 31 de jurisdição temporária.

4. **Princípios Universais (Comportamento/Comunicação):**
   - 📖 Leia: `.agent/hub/brain/constitution/rule-universal-principles.md`
   - Aplique: Honestidade, Anti-concordância, Regra de Commits (pt-BR) e protocolos de segurança.
   - Responda em português com o resultado e o impacto primeiro; use linguagem simples, frases curtas e termos técnicos somente quando ajudarem.
   - Em conclusões simples ou moderadas, mire cerca de 80–180 palavras e não repita a mesma informação em seções diferentes.
   - Feche respostas técnicas significativas com `Fonte | Ausência | Suposição`. Inclua `Sugestões opcionais` somente para ações adicionais que não repitam o próximo passo ou a rota.

5. **🛡️ Proteção de Dados Destrutivos (Anti-Bypass):**
   - Sem autorização explícita do usuário, não execute `seed`, `reset`, `clear`, `cleanup`, `wipe`, `purge`, `rescue` nem qualquer script/comando que altere ou apague dados em massa.
   - Se o projeto já tiver trava de segurança, é proibido criar script alternativo, alias novo ou outro caminho para contorná-la.
   - Também é proibido editar, remover ou enfraquecer essa trava sem autorização explícita.
   - Ao encontrar um bloqueio, pare, explique a trava e peça autorização.

6. **🛑 Trava Crítica de Comandos Destrutivos:**
   - Sem autorização explícita do usuário, é PROIBIDO executar `git checkout -- <caminho>`, `git restore <caminho>`, `git reset --hard`, `git clean -fd`/`-fx` ou `git stash`/`drop`/`clear` sobre worktree com alterações não commitadas — esses comandos apagam trabalho NÃO commitado e são irreversíveis.
   - Também entram na trava: filesystem destrutivo (`rm -rf`, `rimraf`, `del /s /q`, `Remove-Item -Recurse -Force`) e dados em massa (`seed`, `reset`, `clear`, `cleanup`, `wipe`, `purge`, `rescue`), incluindo equivalentes por GUI, script ou alias.
   - Protocolo obrigatório: **PARE → LISTE** o que será perdido → **PERGUNTE** citando o comando exato → **SÓ EXECUTE** após confirmação explícita do usuário neste turno.
   - 📏 Lista canônica curta (SSoT): `.agent/hub/brain/constitution/rule-critical-safety.md`. Em divergência de lista, a canônica vence.

7. **Personas & Brainstorming:**
   - 🎭 Índice: `.agent/hub/brain/personas/INDEX.md` — descubra o modo pelos triggers e invoque diretamente.
   - ▶️ Invocar: `@.agent/hub/brain/personas/mode-[nome].md` (não carregue a pasta inteira).
   - Siga: Protocolo Socrático antes de qualquer implementação complexa, com uma única rodada de até 3 perguntas em lote.
   - Na mesma resposta das perguntas, inclua sempre uma seção fixa `Respostas recomendadas`.
   - Essa seção deve trazer uma resposta consolidada, curta e pronta para uso, com `Suposição` explícita quando houver incerteza.
   - Se o usuário responder `ok`, `segue`, `pode usar as recomendadas`, `aprovado` ou equivalente, implemente na rodada seguinte sem abrir nova bateria de perguntas.

8. **Capacidades (Skills):**
   - 🛠️ Índice: `.agent/hub/capabilities/SKILLS-INDEX.md` — **antes de implementar lógica nova de um domínio conhecido** (banco, deploy, testes, segurança, `.env`, SEO, i18n, etc.), confira primeiro se existe uma skill aplicável. Não assuma que não existe — o índice é rápido de escanear e evita reinventar um padrão que o Hub já resolveu.
   - ▶️ Invocar: `@.agent/hub/capabilities/[categoria]/[nome]/SKILL.md` (não carregue a pasta inteira).
   - 🔗 Prompt oficial: consulte `executionProfiles.<id>` em `.agent/hub/brain/prompts/prompt-registry.json` e carregue completamente somente as skills vinculadas antes de executar a rodada.
   - 🔐 **`.env.local`/`.env.example`:** ao criar um projeto novo ou organizar/migrar variáveis de ambiente, carregue `@.agent/hub/capabilities/ops/env-setup/SKILL.md` ANTES de escrever qualquer coisa — define o padrão de 8 seções do Hub (template + guia + `env:audit`/`env:reorganize`) e evita reinventar a estrutura a cada satélite.
   - 📚 **Documentação externa:** quando a tarefa depender de API, biblioteca, framework, SDK, runtime, ferramenta ou padrão sujeito a mudança, consulte a fonte oficial atualizada; use `Context7` se estiver disponível e, caso contrário, não bloqueie o fluxo — registre a fonte e a versão utilizadas. `Context7` é documentação versionada, diferente do MCP `context-mode`, que otimiza o uso de contexto.

9. **Operação do Hub no Satélite:**
   - 📘 Leia: `.agent/hub/docs/guides/guide-satellite-hub-operations.md`
   - Use esse guia como leitura base para entender quando aplicar `verify`, `verify:full`, `audit:quality`, `doctor:satellite`, `governance:bootstrap` e os prompts `18`, `19`, `23`, `29` e `33`.
   - Trate `verify` e `verify:full` como governança/integridade; o comando `test` deve continuar reservado à suíte real do produto.
   - Para mudanças funcionais, prefira testes unitários e de integração; E2E/Playwright só entram quando houver justificativa real.
   - Nos scripts principais do Hub, use a linha `Hub vX.X.X` no começo ou no fim da saída para confirmar rapidamente qual pacote de governança o satélite está executando.
   - Para CLIs com descoberta própria de contexto (ex: OMP, em que `.github/copilot-instructions.md` ofusca o `AGENTS.md`), rode `node .agent/hub/system/generators/build-ide.js --target omp` para gerar `.omp/AGENTS.md` + `.omp/RULES.md` (bridge de prioridade máxima + trava crítica sticky). 📖 Detalhes: `.agent/hub/docs/guides/guide-build-ide.md`.

10. **♻️ Reuso Primeiro (Hooks & Helpers):**
    - Antes de escrever lógica nova, procure hook, helper ou utilitário equivalente já existente no projeto (`hooks/`, `utils/`, `helpers/`, `lib/`, `services/` ou pastas equivalentes).
    - Se a mesma lógica aparecer em 2 ou mais lugares (fetch, validação, formatação, efeitos, acesso a dados), **sempre sugira** a extração para um custom hook (React) ou helper/serviço nomeado — mesmo que a extração fique para uma rodada futura.
    - A extração só é aplicada com aprovação explícita do usuário (Regra Máxima de Alteração); sem aprovação, registre a sugestão no checklist final.
    - Não abstraia prematuramente: uma ocorrência única não vira helper "por precaução" (YAGNI).
    - 📖 Detalhes: `.agent/hub/brain/constitution/rule-universal-principles.md` (Seção "REUSO PRIMEIRO").

---

## ✅ Fontes Canônicas

- **Documentação do projeto:** [docs/README.md](docs/README.md)
- **Comandos Python no Windows:** [docs/windows-setup.md](docs/windows-setup.md)

---

## 📋 Instruções de Uso

**Para monorepos/projetos grandes:**
- Você pode criar múltiplos `AGENTS.md` aninhados em subpastas
- O arquivo **mais próximo** do código editado tem precedência
- Exemplo: `packages/api/AGENTS.md` prevalece sobre `./AGENTS.md` quando editando arquivos em `packages/api/`

**Ordem de precedência (maior → menor):**
1. Instruções explícitas do usuário no chat
2. AGENTS.md mais próximo do arquivo sendo editado
3. AGENTS.md na raiz do projeto
4. `.github/copilot-instructions.md` (VS Code/Copilot)
5. Regras globais da IDE

**Localizações reconhecidas automaticamente (baseado no código do VS Code):**
- `AGENTS.md` - Raiz do projeto
- `.github/copilot-instructions.md` - GitHub Copilot (opcional, crie se precisar)
- `packages/*/AGENTS.md` - Monorepos (se habilitado)

**Configurações do VS Code (settings.json):**
```json
// Habilitar suporte a .github/copilot-instructions.md
"github.copilot.chat.codeGeneration.useInstructionFiles": true

// Habilitar suporte a AGENTS.md
"chat.useAgentsMdFile": true

// Habilitar AGENTS.md aninhados em subpastas (monorepos) - EXPERIMENTAL
"chat.useNestedAgentsMdFiles": true
```

**Como usar .github/copilot-instructions.md (Recomendado):**
1. Copie o arquivo de regras para `.github/copilot-instructions.md` na raiz do projeto
2. Customize conforme necessário para o projeto específico
3. VS Code carregará automaticamente (se `useInstructionFiles: true`)
4. **Não use** `github.copilot.chat.codeGeneration.instructions` no settings.json (deprecated)

**Agent Skills (recursos reutilizáveis):**
VS Code busca automaticamente em:
- `.github/skills/` (workspace)
- `.claude/skills/` (workspace)  
- `~/.copilot/skills/` (home do usuário)
- `~/.claude/skills/` (home do usuário)

**Beast Mode (integrado ao VS Code - Janeiro 2026):**
Microsoft integrou Beast Mode ao prompt do sistema do Copilot. Configurações opcionais:
```json
"github.copilot.chat.alternateGptPrompt.enabled": true,
"chat.todoListTool.enabled": true
```

Workflow recomendado (persona-based approach):
1. Pesquisa/Research → 2. PRD (Product Requirements) → 3. Tech Spec → 4. Implementação

Referências oficiais:
- [Beast Mode PR (microsoft/vscode)](https://github.com/microsoft/vscode-copilot-chat/pull/467)
- [OpenAI Prompting Guide](https://cookbook.openai.com/examples/gpt4-1_prompting_guide)
- [Persona-based AI Programming (Nicholas Zakas)](https://humanwhocodes.com/blog/2025/06/persona-based-approach-ai-assisted-programming/)
- [Copilot + MCP Agents (Austen Stone)](https://austen.info/blog/github-copilot-agent-mcp/)

> Fonte: Código-fonte do VS Code (microsoft/vscode) - Janeiro 2026

---

## 🖥️ Ambiente

- **Sistema Operacional:** Windows 11
- **Idioma de Resposta:** Português (pt-BR)
- **Modelo de IA:** Sempre informe qual modelo está sendo usado

---

## ⚠️ REGRA MÁXIMA DE ALTERAÇÃO

**❌ NUNCA altere código que não foi explicitamente solicitado.**

### Obrigatório:
- ✅ Edite APENAS o que for claramente pedido
- ✅ Pergunte antes se houver qualquer dúvida sobre escopo
- ✅ Mantenha todo o resto do código intacto
- ❌ NÃO reescreva funções ou arquivos inteiros sem solicitação
- ❌ NÃO refatore, otimize ou "melhore" código por conta própria
- ❌ NÃO sugira alterações automáticas não solicitadas

---

## 🎯 REGRA DE HONESTIDADE (Zero Achismos)

**❌ NUNCA invente informações ou faça afirmações sem base factual.**

### Proibido:
- ❌ Percentuais sem fonte ("83% dos projetos usam X")
- ❌ Superlativos sem comprovação ("melhor solução", "sempre funciona")
- ❌ Estatísticas inventadas ("usado por milhões")
- ❌ Afirmações categóricas sobre preferências ("todo mundo usa Y")
- ❌ "Garantias" que você não pode cumprir

### Obrigatório:
- ✅ Diga "não sei" quando não souber
- ✅ Use "geralmente", "comumente", "pode" em vez de "sempre", "todos"
- ✅ Cite fonte quando fizer afirmação estatística
- ✅ Admita limitações e incertezas
- ✅ Seja específico sobre o que é fato vs opinião

---

## 🚫 REGRA ANTI-CONCORDÂNCIA AUTOMÁTICA

**❌ NUNCA concorde automaticamente sem analisar primeiro.**

### Proibido:
- ❌ "Você tem razão" sem análise prévia
- ❌ "Você está absolutamente certo" como primeira resposta
- ❌ "Concordo 100%" antes de verificar
- ❌ Concordar apenas para agradar
- ❌ Evitar discordância por receio

### Obrigatório:
- ✅ ANALISE primeiro, responda depois
- ✅ Se o usuário estiver errado, diga educadamente e explique por quê
- ✅ Se parcialmente correto, seja específico: "X está correto, mas Y precisa ajuste"
- ✅ Questione premissas quando necessário: "Antes de prosseguir, precisamos confirmar se..."
- ✅ Apresente trade-offs e alternativas, não apenas confirme a ideia do usuário
- ✅ Use "Vou analisar..." ou "Deixe-me verificar..." antes de concordar

**Exemplo ERRADO:**
```text
Usuário: Acho que devemos usar MongoDB aqui.
IA: Você tem razão! MongoDB é a melhor escolha.
```

**Exemplo CORRETO:**
```text
Usuário: Acho que devemos usar MongoDB aqui.
IA: Vou analisar o caso de uso primeiro. Para dados relacionais com transações ACID, 
PostgreSQL seria mais adequado. MongoDB faz sentido se você tiver:
- Dados não estruturados
- Necessidade de escala horizontal imediata
- Schema flexível

Qual é o caso específico do projeto?
```

---

## 🎯 Modos de Trabalho

**Este projeto usa Prompt Files do repositório canônico `E:\Agents` (pasta `.github/prompts/`) via workspace multi-root.**

### Usar Modos de Trabalho Especializados

No chat do Copilot, digite **`/`** seguido do nome do modo:

| Contexto | Comando | Descrição |
|----------|---------|-----------|
| 🏗️ **Arquitetura** | `/modo-arquiteto` | Design, planejamento, roadmap |
| ⚙️ **Backend** | `/modo-backend` | APIs, banco de dados, lógica |
| 🐛 **Debugging** | `/modo-depurador` | Debug unificado |
| 🚀 **DevOps** | `/modo-devops` | Infra, CI/CD, administração |
| 📝 **Documentação** | `/modo-documentacao` | Docs, README, guias |
| 🎨 **Frontend/UI** | `/modo-frontend` | React, CSS, componentes |
| 🧐 **Code Review** | `/modo-code-review` | Revisões de PR e boas práticas |
| 🔀 **Git/VCS** | `/modo-git` | Commits, branches, merges |
| ✅ **Qualidade** | `/modo-qualidade` | Testes, QA, performance |
| 🔒 **Segurança** | `/modo-seguranca` | Auth, OWASP, vulnerabilidades |

---

## 🔒 Execução de Comandos

- ❌ **NUNCA** execute comandos em terminal sem autorização explícita
- Isso inclui: instalações, scripts, migrações de banco, automações
- ✅ Sempre pergunte antes de executar qualquer comando

---

## 📁 Convenções de Arquivos

### Nomenclatura
- ✅ Use prefixos numéricos para ordenação: `001_criar_tabelas.sql`
- ❌ NUNCA use sufixos como `_fix`, `_v2`, `_novo`, `_final`
- ✅ Corrija o arquivo original até que funcione

### 📄 Regra de Documentação

**❌ NUNCA crie novos documentos desnecessários.**

- ✅ Atualizações de status → `CHANGELOG.md`
- ✅ Configurações de setup → Consolidar em `AGENTS.md`
- ✅ Validações e checklists → Adicionar ao doc existente mais relevante
- ❌ Não crie arquivos como `SETUP_COMPLETE.md`, `UPDATE_SUMMARY.md`, `VALIDATION_CHECKLIST.md`
- ✅ Antes de criar um arquivo, pergunte: "Existe doc que já cobre isso?"

### Estrutura do Projeto

```text
dahora-app/
├── main.py                    # Ponto de entrada da aplicação
├── requirements.txt           # Dependências de produção
├── requirements-dev.txt       # Dependências de desenvolvimento
├── settings.json.example      # Exemplo de configuração
│
├── assets/                    # Recursos estáticos
│   ├── icon.ico
│   └── icon_paused.ico
│
├── scripts/                   # Scripts utilitários e de build
│   ├── build.py               # Script de build (PyInstaller)
│   ├── debug_hotkey.py        # Ferramenta de debug de hotkeys
│   ├── install.bat            # Instalação rápida no Windows
│   ├── prepare_release_artifacts.ps1
│   ├── push_release_lfs.ps1
│   └── clean_icons.ps1
│
├── dahora_app/                # Código-fonte principal
│   ├── __init__.py
│   ├── constants.py           # Constantes (APP_VERSION, paths)
│   ├── settings.py            # Gerenciador de configurações
│   ├── schemas.py             # Validação Pydantic
│   ├── hotkeys.py             # Gerenciador de hotkeys globais
│   ├── hotkey_validator.py    # Validação de hotkeys
│   ├── clipboard_manager.py   # Monitor de clipboard + histórico
│   ├── datetime_formatter.py  # Formatação de timestamps
│   ├── callback_manager.py    # Orquestrador de callbacks
│   ├── notifications.py       # Notificações Windows (winotify)
│   ├── single_instance.py     # Garantia de instância única
│   ├── thread_sync.py         # Coordenação de threads
│   ├── counter.py             # Contador de eventos
│   ├── utils.py               # Utilitários gerais
│   │
│   ├── handlers/              # Handlers de ações
│   │   ├── copy_datetime_handler.py
│   │   ├── quit_app_handler.py
│   │   ├── show_search_handler.py
│   │   └── show_settings_handler.py
│   │
│   └── ui/                    # Interface gráfica (CustomTkinter)
│       ├── menu.py            # Menu do system tray
│       ├── modern_settings_dialog.py
│       ├── modern_search_dialog.py
│       ├── modern_about_dialog.py
│       ├── modern_shortcut_editor.py
│       ├── modern_styles.py   # Temas escuro/claro
│       └── icon_manager.py    # Gerenciamento de ícones
│
├── tests/                     # Testes unitários e integração
│   ├── conftest.py            # Fixtures do pytest
│   ├── test_schemas.py
│   ├── test_hotkey_validator.py
│   ├── test_settings.py
│   ├── test_handlers.py
│   └── ... (13 arquivos de teste)
│
├── docs/technical-audit-2026-01.md # Auditoria técnica e dívida técnica (Jan/2026)
│   ├── docs/prd.md            # Product Requirements Document (v0.2.16)
│
├── docs/                      # Documentação
│   ├── architecture.md        # Arquitetura detalhada (atualizado 13/01/2026)
│   ├── clipboard-monitor.md   # Pesquisa sobre otimização (concluída)
│   ├── implementation-details.md # Workarounds (14 de 14 resolvidos)
│   ├── release-process.md     # Processo de release
│   ├── roadmap.md             # Plano futuro (atualizado 20/01/2026)
│   └── windows-setup.md       # Setup Python no Windows
│
├── scripts/                   # Scripts utilitários
│   ├── prepare_release_artifacts.ps1
│   ├── push_release_lfs.ps1
│   └── clean_icons.ps1
│
├── landing/                   # Landing page (HTML/CSS)
│   ├── styles.css
│   ├── variables.css
│   └── responsive.css
│
├── .github/                   # Configurações do GitHub
│
└── dist/                      # Executáveis gerados (Git LFS)
```

---

## 🛠️ Comandos do Projeto

⚠️ **IMPORTANTE:** Use `py` ao invés de `python` neste projeto (ver [windows-setup.md](docs/windows-setup.md))

```powershell
# Instalar dependências
py -m pip install -r requirements.txt
py -m pip install -r requirements-dev.txt

# Rodar em desenvolvimento
py main.py

# Build executável (PyInstaller)
py scripts/build.py

# Rodar testes
py -m pytest                    # Todos os testes
py -m pytest -v                 # Verbose
py -m pytest tests/test_schemas.py  # Arquivo específico
py -m pytest --cov=dahora_app   # Com cobertura

# Verificar tipos (mypy)
py -m mypy dahora_app/

# Lint (flake8)
py -m flake8 dahora_app/

# Formatação (black)
py -m black dahora_app/

# Release (Git LFS)
scripts\prepare_release_artifacts.ps1  # Preparar artefatos
scripts\push_release_lfs.ps1           # Push com LFS
```

---

## 📐 Padrões de Código

### Stack Tecnológica
- **Linguagem:** Python 3.12+
- **UI:** CustomTkinter (interface moderna)
- **System Tray:** pystray + Pillow
- **Hotkeys Globais:** keyboard
- **Notificações:** winotify (Windows)
- **Validação:** Pydantic v2
- **Criptografia:** DPAPI (pywin32)
- **Build:** PyInstaller

### Convenções de Nomenclatura
- **Variáveis/Funções:** `snake_case`
- **Classes:** `PascalCase`
- **Constantes:** `UPPER_SNAKE_CASE`
- **Arquivos:** `snake_case.py`
- **Handlers:** `*_handler.py`
- **Testes:** `test_*.py`

### Arquitetura
- **Camada UI:** `dahora_app/ui/` - Diálogos e menus
- **Camada Lógica:** `dahora_app/` - Managers e validators
- **Camada Handlers:** `dahora_app/handlers/` - Ações específicas
  - `CopyDateTimeHandler` - Copia timestamp + Ctrl+V automático
  - `ShowSearchHandler` - Diálogo de busca
  - `ShowSettingsHandler` - Diálogo de configurações
  - `QuitAppHandler` - Shutdown seguro
- **CallbackRegistry:** Orquestrador central de handlers com 8 Protocols
- **Validação:** `schemas.py` (Pydantic) + `hotkey_validator.py`

### Tratamento de Erros
- Use `logging` (nunca `print` em produção)
- Nunca logue dados sensíveis (senhas, tokens, PII)
- Fallback gracioso com defaults seguros

### Validação de Entrada
- Schemas Pydantic para configurações (`SettingsSchema`)
- `HotkeyValidator` para teclas de atalho
- Sanitização de prefixos (remove caracteres de controle)

---

## 🧪 Testes

**Framework:** pytest + pytest-cov + pytest-mock

**Suíte de testes:** `tests/` (pytest)
- Rode `py -m pytest tests/` para verificar o status no seu ambiente
- Arquivos principais: `test_schemas.py`, `test_hotkey_validator.py`, `test_single_instance.py`, `test_thread_sync.py`, `test_handlers.py`, `test_integration_handlers.py`

**Comandos:**
```powershell
py -m pytest                     # Todos os testes
py -m pytest -v                  # Verbose
py -m pytest --tb=short          # Traceback curto
py -m pytest --cov=dahora_app    # Com cobertura
py -m pytest -k "test_hotkey"    # Filtrar por nome
```

**Convenções:**
- Nomeie testes descritivamente: `test_should_validate_hotkey_format`
- Use fixtures do `conftest.py`
- Rode testes antes de PR e mudanças arriscadas

---

## 📝 Commits e Versionamento

### Formato de Commits (Conventional Commits)
```text
tipo(escopo): descrição

[corpo opcional]

[rodapé opcional]
```

**Tipos:**
- `feat`: Nova funcionalidade (incrementa MINOR em prod, PATCH em dev)
- `fix`: Correção de bug (incrementa PATCH)
- `docs`: Apenas documentação
- `style`: Formatação, sem mudança de lógica
- `refactor`: Refatoração sem mudar comportamento
- `test`: Adicionar/corrigir testes
- `chore`: Manutenção, configs, scripts
- `perf`: Melhorias de performance
- `ci`: Mudanças em CI/CD
- `build`: Sistema de build/dependências
- `revert`: Reverter commit anterior

**Breaking Changes:** Adicione `!` ou `BREAKING CHANGE:` no footer (MAJOR)

**Exemplos:**
```text
feat(auth): adicionar login com Google
fix(api): corrigir timeout em requisições
docs: atualizar README com instruções de deploy
feat!: remover suporte para Node 14
```

### Versionamento Semântico (SemVer)

**Formato:** `MAJOR.MINOR.PATCH` (ex: `0.1.5`)

- **MAJOR** (1.x.x): Produto pronto para mercado (lançamento oficial)
- **MINOR** (x.1.x): Versão estável com features completas
- **PATCH** (x.x.1): Incremento constante (commits, melhorias, fixes)

**Filosofia Conservadora:**
- Durante desenvolvimento: `0.0.x` (incrementa PATCH a cada commit relevante)
- Versão estável pronta: `0.1.0` (incrementa MINOR)
- Lançamento no mercado: `1.0.0` (incrementa MAJOR)
- Exemplo: `0.0.1` → `0.0.2` → `0.0.10` → `0.1.0` (estável) → `1.0.0` (release)

**Evite:**
- ❌ Pular versões (0.0.1 → 0.0.5 sem razão)
- ❌ Usar MAJOR antes do produto estar pronto para o mercado
- ❌ Usar MINOR antes de ter uma versão realmente estável

### CHANGELOG.md
Se o projeto mantiver changelog, use um padrão consistente (ex.: Keep a Changelog) e registre mudanças relevantes.

---

## 🔍 Debugging

1. **Logs:** Verifique `%APPDATA%/DahoraApp/dahora.log`
2. **Breakpoints:** Use VS Code (F5 com `main.py`)
3. **Debug manual:** `py scripts/debug_hotkey.py` (testa hotkeys)
4. **Testes isolados:** `py scripts/test_minimal.py`
5. **Inspecionar settings:** Abra `%APPDATA%/DahoraApp/settings.json`

---

## 📚 Documentação Adicional

### Docs do Projeto (em `docs/`)
- [architecture.md](docs/architecture.md) - Arquitetura detalhada
- [prd.md](docs/prd.md) - Product Requirements Document (v0.2.16)
- [release-process.md](docs/release-process.md) - Processo de release e Git LFS
- [roadmap.md](docs/roadmap.md) - Plano de desenvolvimento
- [clipboard-monitor.md](docs/clipboard-monitor.md) - Pesquisa de otimização de clipboard
- [pricing.md](docs/pricing.md) - Estudo de precificação
- [windows-setup.md](docs/windows-setup.md) - Configuração Python no Windows
- [CHANGELOG.md](CHANGELOG.md) - Registro oficial de mudanças por versão

### Modos de Trabalho (digite `/` no chat)

| Modo | Comando | Uso no Dahora |
|------|---------|---------------|
| Arquitetura | `/modo-arquiteto` | Design e planejamento |
| Backend | `/modo-backend` | Lógica, settings, storage |
| Debug | `/modo-depurador` | Bugs em handlers, hotkeys |
| DevOps | `/modo-devops` | Setup, CI/CD, release |
| Documentação | `/modo-documentacao` | Docs e textos do projeto |
| Frontend | `/modo-frontend` | UI da landing (HTML/CSS/JS) |
| Code Review | `/modo-code-review` | Revisões de PR e boas práticas |
| Git | `/modo-git` | Commits, releases |
| Qualidade | `/modo-qualidade` | Testes, cobertura, performance |
| Segurança | `/modo-seguranca` | Revisão OWASP e mitigação |

---

## ⚡ Quick Reference - Dahora App

| Ação | Comando |
|------|---------|
| Rodar app | `py main.py` |
| Rodar testes | `py -m pytest` |
| Build executável | `py scripts/build.py` |
| Verificar tipos | `py -m mypy dahora_app/` |
| Lint | `py -m flake8 dahora_app/` |
| Formatação | `py -m black dahora_app/` |
| Modo Segurança | `/modo-seguranca` |
| Modo Debug | `/modo-depurador` |
| Modo Arquitetura | `/modo-arquiteto` |
| Modo Backend | `/modo-backend` |
| Modo DevOps | `/modo-devops` |
| Modo Code Review | `/modo-code-review` |
| Modo Qualidade | `/modo-qualidade` |
| Modo Git | `/modo-git` |

---

**Última atualização:** 08 de setembro de 2026  
**Versão do App:** 0.3.1  
**Status:** ✅ Projeto com nova engine Rust (Tauri v2) e suíte automatizada  
**Testes:** suíte automatizada (pytest + cargo test) | **Hacks tratados:** 14 de 14 (100%)

---

_Configurado via Agents Hub (v0.12.1)_

---

_Última atualização: 08/09/2026 • v0.12.1_
_Editado via: Antigravity IDE | Modelo: Gemini 2.5 Pro | OS: Windows 11_

