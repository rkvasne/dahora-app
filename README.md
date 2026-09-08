<div align="center">
  <h1>📅 Dahora App</h1>
</div>

<div align="center">

![Dahora App Logo](assets/dahora_icon.png)

**O gerenciador de timestamps definitivo para Windows.**  
*Cole datas e horas formatadas instantaneamente com atalhos personalizáveis.*

[![Version](https://img.shields.io/badge/version-0.3.1-blue.svg?style=for-the-badge)](https://github.com/rkvasne/dahora-app/releases)
[![Python](https://img.shields.io/badge/python-3.12+-green.svg?style=for-the-badge)](https://www.python.org/)
[![License](https://img.shields.io/badge/license-MIT-orange.svg?style=for-the-badge)](https://choosealicense.com/licenses/mit/)
[![Tests](https://img.shields.io/badge/tests-automated-brightgreen.svg?style=for-the-badge)](tests/README.md)
[![Architecture](https://img.shields.io/badge/architecture-secure-brightblue.svg?style=for-the-badge)](docs/architecture.md)

[Funcionalidades](#-funcionalidades) • [Instalação](#-instalação) • [Como Usar](#-como-usar) • [Configuração](#-configuração) • [Documentação](#-documentação) • [Apoie o Projeto](#-apoie-o-projeto-opcional)

</div>

---

## Por que Dahora App?

Cansado de digitar datas manualmente? O **Dahora App** é um utilitário de sistema leve e poderoso que revoluciona como você lida com timestamps. Ele roda silenciosamente no system tray e permite que você cole a data e hora atual formatada em qualquer lugar, com uma única hotkey.

**Novidades (Janeiro 2026):** Migração completa para handlers, 8 Protocols para type hints e UI thread-safe. Veja [technical-audit-2026-01.md](docs/technical-audit-2026-01.md) para auditoria e próximos passos.  
**Nova Edição Nativa em Rust (Setembro 2026):** Disponível na pasta [`dahora-rust/`](dahora-rust/README.md) a nova versão do Dahora App baseada em Rust + Tauri v2 + React, com binário de 5.1 MB, consumo de apenas ~25 MB de RAM e 0% de CPU em repouso.

> **Terminologia:** a UI/landing usam PT‑BR 100% (ex.: “área de transferência”, “bandeja do sistema”, “atalhos”).
> A documentação técnica pode usar termos comuns em inglês (ex.: `clipboard`, `system tray`, `hotkeys`). Veja [Glossário por superfície (terminologia)](docs/README.md#glossário-por-superfície-terminologia).

## ✨ Funcionalidades

### ⚡ Produtividade Instantânea
- **Colagem Automática:** Pressione `Ctrl+Shift+Q` e o timestamp aparece onde seu cursor estiver.
- **Preservação de Clipboard:** Sistema preserva seu clipboard automaticamente. Cola timestamp e restaura o conteúdo original.
- **Atalhos Ilimitados:** Crie atalhos personalizados com prefixos próprios. Interface CRUD completa para gerenciar com eficiência.

### 🎨 Interface Moderna e Limpa
- **Design Renovado:** Interface renovada com design limpo e organizado.
- **Foco na Usabilidade:** Experiência do usuário otimizada e intuitiva.
- **Visual Profissional:** Cards e painéis com estética moderna.

### 📋 Histórico Inteligente
- **Armazenamento Seletivo:** Não salva timestamps gerados pelo próprio app no histórico.
- **Busca Rápida:** Pressione `Ctrl+Shift+F` para busca instantânea no histórico.
- **Privacidade:** Totalmente offline (sem telemetria), dados locais e histórico criptografado no Windows (DPAPI).

### ⚙️ Controle Total
- **Painel Completo:** 6 seções para controle total do aplicativo (inclui “Sobre”).
- **Configuração Flexível:** Configure formatos, delimitadores e teclas.
- **Execução Invisível:** Colagem instantânea sem popups desnecessários.

---

## 📥 Instalação

### Opção 1: Executável (Recomendado)
Não requer Python instalado. Basta baixar e rodar.

1. Baixe o arquivo `DahoraApp_latest.zip` (Assets do GitHub Release):
   - https://github.com/rkvasne/dahora-app/releases/latest/download/DahoraApp_latest.zip
2. (Alternativa) Vá para a página de [Releases](https://github.com/rkvasne/dahora-app/releases) e baixe o `DahoraApp_vX.Y.Z.zip`.
3. Extraia o ZIP e execute `DahoraApp_vX.Y.Z.exe`. O ícone aparecerá no system tray (próximo ao relógio).

### Opção 2: Rodar do Código Fonte

```bash
# 1. Clone o repositório
git clone https://github.com/rkvasne/dahora-app.git
cd dahora-app

# 2. Instale as dependências
py -m pip install -r requirements.txt

# 3. Execute
# 3. Execute
py main.py
```

---

## 🎮 Como Usar

### Hotkeys Globais
| Atalho | Ação |
|--------|------|
| `Ctrl+Shift+Q` | **Cola** o timestamp atual (ex: `[29.11.2025-22:45]`) |
| `Ctrl+Shift+F` | Abre a **Busca no Histórico** |
| `Ctrl+Shift+R` | Recarrega o menu do system tray |

### Menu do system tray
Clique com o botão direito no ícone do relógio na barra de tarefas:

- **Copiar Data/Hora:** Copia o timestamp para o clipboard e tenta colar automaticamente (preserva o clipboard original).
- **Buscar no Histórico:** Abre a janela de busca.
- **Configurações:** Abre o painel de controle completo.
- **Últimos Itens:** Acesso rápido aos 5 últimos textos copiados.

### Criando Atalhos Personalizados
1. Abra **Configurações** > **Atalhos Personalizados**.
2. Clique em **Adicionar**.
3. Defina um **Prefixo** (ex: `log`).
4. Clique em **Detectar** e pressione as teclas desejadas (ex: `Ctrl+L`).
   - Nota: algumas combinações são reservadas e serão bloqueadas nos atalhos personalizados (ex.: `Ctrl+C/V/X/A/Z` e as hotkeys do app como `Ctrl+Shift+Q/F/R` por padrão).
5. Pronto! Agora `Ctrl+L` cola `[log-DATA-HORA]`.

---

## 🛠 Configuração

O Dahora App é altamente configurável através do menu **Configurações**:

- **Geral:** Altere o formato da data (códigos `strftime`), delimitadores e comportamento ao iniciar.
- **Histórico:** Ajuste quantos itens manter e a sensibilidade do monitoramento.
- **Notificações:** Ative/desative notificações do Windows (toasts) ou popups rápidos.
- **Teclas:** Redefina as hotkeys globais de busca e recarregamento.
- **Avançado:** Ajuste logs e otimizações internas.
  - **Tamanho máximo do log (MB)** (`log_max_bytes`): padrão 1 MB (recomendado 1–5 MB).
  - **Backups do log** (`log_backup_count`): padrão 1 (recomendado 1–2).
  - **Delay de pré-aquecimento da UI (ms)** (`ui_prewarm_delay_ms`): padrão 700 ms.
  - **Janela de cache do menu (ms)** (`tray_menu_cache_window_ms`): padrão 200 ms.

Os dados são salvos localmente em `%APPDATA%\DahoraApp`.

---

## 📚 Documentação

Toda documentação está organizada em `docs/` com entrada centralizada:

### 👉 **[docs/README.md](docs/README.md)** - Documentação (comece aqui!)

### Destaques:
- **[CHANGELOG.md](CHANGELOG.md)** - Registro oficial de mudanças por versão
- **[architecture.md](docs/architecture.md)** - Arquitetura técnica e componentes
- **[release-process.md](docs/release-process.md)** - Processo de build, release e Git LFS

### 🤖 IA Context
- **[AGENTS.md](AGENTS.md)** - Instruções técnicas para agentes de IA e modos disponíveis

---

## 📂 Estrutura do Projeto

```
dahora-app/
├── main.py                      # Entry point
├── index.html                   # Landing page (site)
├── assets/                      # Imagens e ícones
│   ├── icon.ico
│   └── dahora_icon.png
│
├── scripts/                     # Scripts utilitários e de build
│   ├── build.py                 # Script de build (PyInstaller)
│   ├── install.bat              # Script de instalação rápida
│   └── README.md                # Doc dos scripts
│
├── tests/                       # Testes automatizados
│   └── README.md                # Doc dos testes
│
├── dahora_app/                  # Core package
│   ├── handlers/                # Handlers de ações (callbacks)
│   ├── ui/                      # Interface (CustomTkinter/Pystray)
│   ├── clipboard_manager.py     # Monitoramento e histórico
│   ├── hotkeys.py               # Hotkeys globais
│   ├── settings.py              # Configurações e persistência
│   └── constants.py             # Constantes (APP_VERSION)
│
└── docs/                        # Documentação Centralizada
    ├── README.md                # Índice centralizado (comece aqui!)
    ├── architecture.md          # Arquitetura técnica
    ├── github-guide.md          # GitHub CLI (autenticação, releases, workflows)
    ├── implementation-details.md # Workarounds e decisões não-ideais
    ├── pricing.md               # Estudo histórico de precificação
    ├── release-process.md       # Build/Release/ZIP/LFS
    ├── roadmap.md               # Próximos passos
    └── windows-setup.md         # Configuração do Python no Windows (use `py`)
```

## 🔒 Segurança & Qualidade

### Status de Implementação
- ✅ **Fase 1:** Endurecimento de segurança
  - Hotkey validation
  - Pydantic schemas
  - Type hints
  
- ✅ **Fase 4:** Gerenciador de instância única
  - Windows mutex (21 testes)
  - Instance protection
  
- ✅ **Fase 5:** Sincronização de threads
  - Race condition fixes
  - Safe shutdown coordination
  - UI root thread-safety (Lock)
  
- ✅ **Fase 6:** Consolidação da lógica de callbacks
  - `CallbackRegistry` com 4 handlers
  - 8 Protocols para type hints
  - `_sync_all_components()` centralizado
  
**Testes:** 273 testes automatizados via pytest (veja [tests/README.md](tests/README.md)).

### Documentação
Comece por [docs/README.md](docs/README.md).

---

## 🤝 Contribuindo

Veja [CONTRIBUTING.md](CONTRIBUTING.md).

---

## 🤖 Desenvolvimento com Agentes de IA

Este projeto usa **Prompt Files** do repositório canônico `E:\Agents` (pasta `.github/prompts/`) via workspace multi-root para integração com VS Code Copilot.

**Documentação completa:** [AGENTS.md](AGENTS.md)

---

## ☕ Apoie o Projeto (Opcional)

Se o Dahora App te ajuda no dia a dia e você quiser apoiar o desenvolvimento, você tem várias formas de contribuir financeiramente:

### 💳 Métodos de Doação

- **GitHub Sponsors** → https://github.com/sponsors/rkvasne
- **Mercado Pago** (Brasil) → https://link.mercadopago.com.br/kvasne
- **PayPal** (Internacional) → https://www.paypal.com/donate/?hosted_button_id=JJFQZK647286S
- **Pix** (Brasil) → `fa550c5d-fdaf-4484-b52b-760071fe524d`

### 📱 QR Codes (Pix / PayPal)

Escaneie para doação rápida via **Pix** ou **PayPal**:

<div align="center">

| Pix | PayPal |
|:---:|:------:|
| <img src="landing/images/qr_pix.png" alt="QR Pix" width="150" height="150"> | <img src="landing/images/qr_paypal.png" alt="QR PayPal" width="150" height="150"> |

</div>

### 🤝 Outras Formas de Apoio

Não tem condições financeiras? Sem problema! Você também pode ajudar:
- Contribuindo com **issues, PRs e sugestões** de melhoria
- Divulgando o projeto com amigos e na comunidade
- Reportando bugs e sugestões de features

> **Nota:** O Dahora App permanece **100% open-source e gratuito**. Doações são completamente opcionais e ajudam a manter o ritmo de desenvolvimento e novas features.

---

## 🔒 Privacidade

**Resumo:** o Dahora App opera **totalmente offline** e **não coleta telemetria**.

Detalhes em [PRIVACY.md](PRIVACY.md).

---

## 👨‍💻 Autor

Desenvolvido por **Raphael Kvasne**.

- 🌐 **Projeto**: [github.com/rkvasne/dahora-app](https://github.com/rkvasne/dahora-app)
- 👨‍💻 **Portfolio**: [kvasne.com](https://kvasne.com)
- 📧 **Email**: [raphael@kvasne.com](mailto:raphael@kvasne.com)
- 💼 **LinkedIn**: [Raphael Kvasne](https://www.linkedin.com/in/rkvasne/)

---

## 📄 Licença

Este projeto está licenciado sob a licença MIT - veja o arquivo [LICENSE.md](LICENSE.md) para detalhes.
