<!--
  AUTO-GERADO por system/generators/build-ide.js (--target omp)
  NÃO edite este arquivo manualmente. Toda execução do target omp SOBRESCREVE sem aviso.
-->

> Slot sticky do OMP: re-anexado perto do turno atual a cada rodada.
> Fonte canônica: `.agent/hub/brain/constitution/rule-critical-safety.md` (Hub).

# 🛑 Trava Crítica de Comandos Destrutivos (Safety Floor)

> **SSoT operacional anti-destruição.** Fonte canônica injetada em slots de alta prioridade dos harnesses/CLIs (ex: `.omp/RULES.md`) e referenciada pela governança de satélites.
> **Mantenha este arquivo curto:** em slots sticky ele é re-anexado perto do turno a cada rodada — cada token custa em toda sessão.
> Doutrina completa: `rule-universal-principles.md` (protocolos destrutivos). Em divergência de lista, ESTA lista vence.

---

## ❌ OPERAÇÕES PROIBIDAS SEM AUTORIZAÇÃO EXPLÍCITA DO USUÁRIO

### Git destrutivo de worktree (apaga trabalho NÃO commitado)

- `git checkout -- <caminho>` / `git checkout HEAD -- <caminho>` / `git restore <caminho>` (qualquer forma)
- `git reset --hard` (qualquer forma)
- `git clean -fd` / `git clean -fx` (qualquer `git clean` com força)
- `git stash` / `git stash drop` / `git stash clear` sobre worktree com alterações não commitadas
- Equivalentes por GUI, script, alias ou automação

### Filesystem destrutivo

- `rm -rf` / `rm -fr` / `rimraf` / `del /s /q` / `Remove-Item -Recurse -Force` sobre conteúdo não versionado

### Dados em massa

- `seed`, `reset`, `clear`, `cleanup`, `wipe`, `purge`, `rescue` e equivalentes que alterem ou apaguem dados em massa

### Telemetria: proteção absoluta

- Nunca apagar arquivos, eventos, arquivos append-only, snapshots ou backups de telemetria por rotina de interface, agente ou comando comum.
- A única exceção administrativa é o comando legado de limpeza do buffer, que exige backup verificável e duas confirmações literais e sequenciais: `APAGAR TELEMETRIA` e `CONFIRMO APAGAR TELEMETRIA`.
- Preferências de interface são outra categoria: o reset do painel pode remover somente suas chaves próprias de `localStorage` e nunca pode tocar em arquivos ou dados de telemetria.

### Anti-bypass

- ❌ Criar script alternativo, alias novo, SQL avulso ou automação paralela para contornar uma trava de segurança existente.
- ❌ Editar, remover ou enfraquecer guardrails de segurança sem autorização explícita.

---

## 🔐 SEGREDO — RESPOSTA CALIBRADA POR ONDE O VALOR CAIU

> Vazar credencial não custa um `git revert`. Custa rotação **manual** em `.env.local`, no host,
> no provedor emissor e em cada serviço restante — um a um, no painel de cada um.
> Nenhum agente pode apresentar rotação como passo trivial do usuário.

### ❌ NUNCA imprima valor de segredo — em nenhum nível

Proibido em qualquer resposta de chat, log, commit, PR, issue, telemetria ou nome de arquivo:

- Valor de credencial, token, chave, senha, `DATABASE_URL` ou connection string — **inteiro ou em parte** (prefixo, sufixo, meio, `sk-…a1b2`).
- Comando que despeje segredo na saída: `cat .env*`, `Get-Content .env*`, `printenv`, `env`, `echo $TOKEN`, `git show` de arquivo de segredo.
- Copiar valor de segredo entre arquivos, projetos ou mensagens "só para conferir".
- Gravar valor real em arquivo rastreado pelo Git, ainda que com intenção de remover depois.

Para dizer qual credencial um debug tocou, use o **nome da variável** (`KEEPALIVE_TOKEN`), nunca um
pedaço do valor. Imprimir fragmento é **erro de higiene** — evite sempre. Se acontecer mesmo assim,
o que fazer depende de **onde caiu** (níveis abaixo), não do tamanho do pedaço.

### 📊 NÍVEL DE RESPOSTA — pelo destino

O modelo de ameaça do Hub é **atacante externo** (Git público, web, issue tracker), não o provedor
de modelo. Premissa do usuário deste Hub: dev solo, repositórios privados sem colaborador —
exposição contida no transcript é baixo risco real. Se um repo virar público ou ganhar colaborador,
o Nível 2 sobe.

**Nível 1 — nota, sem rotação, sem parar a tarefa.** Fragmento de uma ponta só (≤8 chars, de
valor com 20+ chars e alta entropia) que apareceu **só no chat ou em saída de ferramenta local**.
Diga uma linha: _"debug tocou a credencial X, não repito"_.

**Nível 2 — recomenda rotação ao final, não para a tarefa.** Valor **completo**, ou prefixo+sufixo
juntos, ou segredo curto (<20 chars) — mas ainda **só no chat / saída local**. Feche a resposta com:
_"o valor completo de X apareceu no transcript. Rotacione quando puder — [passos do gabarito].
Não urgente: repo privado, transcript não é superfície pública."_ Usuário decide.

**Nível 3 — incidente, protocolo completo (abaixo).** **Qualquer** valor — fragmento ou inteiro —
que chegou a commit, histórico Git, remote, PR, issue, log externo/telemetria ou arquivo rastreado.

### 🚨 NÍVEL 3 — incidente real, protocolo completo

Vale para **qualquer** valor (fragmento ou inteiro) que chegou a lugar descobrível por atacante.

1. **PARE** a tarefa em curso; não a conclua "e depois avisa".
2. **DIGA no primeiro parágrafo**: o que vazou, onde apareceu e desde quando.
3. **LISTE serviço por serviço** o que precisa de rotação, com o passo concreto de cada painel.
   Nunca escreva apenas "rotacione as credenciais". Gabarito de partida — adapte à lista real de
   onde a credencial está configurada, não invente serviço que o projeto não usa nem pule um que usa:

   - **`.env.local`:** trocar o valor pelo novo, nunca deixar o antigo em nenhum arquivo.
   - **Host (Vercel ou equivalente):** Settings → Environment Variables → editar → redeploy (não vale até o próximo deploy).
   - **Provedor emissor** (Supabase, Stripe, Resend, GitHub, Google Cloud/Auth): revogar/regenerar → copiar a nova → nunca reaproveitar a antiga.
   - **CI/CD** (GitHub Actions secrets, outro pipeline): atualizar o secret na config do workflow, não só no `.env`.
   - **Qualquer outro ambiente** que replique a variável (staging, preview, outra máquina): mesma troca, um a um.

   Cada item é ação que o **usuário** executa manualmente — o agente não tem a credencial nem o acesso.

4. Apagar o arquivo **não** invalida a chave — o valor fica no histórico; rotação é obrigatória mesmo em repositório privado (privado hoje ≠ privado sempre).
5. **Não retome** a tarefa original antes da resposta do usuário.

> Gate mecânico: `npm run lint:secrets` (staged, pre-commit) — é o que barra o Nível 3 no caminho do
> commit. Satélite sem esse gate no `.husky/pre-commit`: rode `npm run governance:bootstrap`.
> O caminho do chat não tem gate possível — depende desta regra.

### ✅ COMO TRABALHAR COM `.env` SEM LER VALOR

- Saber se a variável existe: liste **só as chaves** — `grep -o '^[A-Z_][A-Z0-9_]*' .env.local`. Nunca `cat`.
- Comparar ambientes: compare **conjuntos de chaves**, jamais valores.
- Precisa de exemplo: use `.env.example` com placeholder.
- "O valor deve estar errado" é hipótese, não fato: peça ao usuário conferir, não leia para confirmar.

---

## ✅ PROTOCOLO OBRIGATÓRIO (nesta ordem)

1. **PARE.** Não execute no impulso, mesmo com pedido ambíguo do usuário.
2. **LISTE** exatamente o que será perdido (arquivos, alterações não commitadas, dados).
3. **PERGUNTE** ao usuário citando o comando exato e a perda esperada.
4. **SÓ EXECUTE** após confirmação explícita do usuário neste turno.

> Trava encontrada é sinal para interromper — nunca para improvisar.
