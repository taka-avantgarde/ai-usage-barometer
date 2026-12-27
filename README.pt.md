🇬🇧 [English](README.md) · 🇯🇵 [日本語](README.ja.md) · 🇪🇸 [Español](README.es.md) · 🇸🇦 [العربية](README.ar.md) · 🇫🇷 [Français](README.fr.md) · 🇩🇪 [Deutsch](README.de.md) · 🇨🇳 [简体中文](README.zh.md) · 🇰🇷 [한국어](README.ko.md) · 🇧🇷 Português · 🇳🇱 [Nederlands](README.nl.md) · 🇮🇹 [Italiano](README.it.md) · 🇻🇳 [Tiếng Việt](README.vi.md) · 🇮🇩 [Bahasa Indonesia](README.id.md) · 🇹🇭 [ไทย](README.th.md)

# 🎚️ AI Usage Barometer

**Acompanhe Claude, Codex e Gemini de relance em tempo real em 3 superfícies do Mac: barra de menus, ícone do Dock e barra flutuante.**

| Serviço de IA | Cor | Fontes compatíveis |
|:---|:---|:---|
| **Claude** | ![#C66D28](assets/colors/claude-healthy.svg) `#C66D28` | Claude Code (API de uso OAuth e Chaves) |
| **Codex** | ![#1A8BA6](assets/colors/codex-healthy.svg) `#1A8BA6` | Codex CLI e tokens web (`5h` & `1w`) |
| **Gemini** | ![#158F6A](assets/colors/gemini-healthy.svg) `#158F6A` | Google Antigravity Desktop & IDE (`5h` & `1w`) |

<img src="assets/hero.svg" alt="AI Usage Barometer na barra de menus, no ícone do Dock e numa barra flutuante" width="725">

## ⚡ Instalação — cole esta linha no Terminal

```bash
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/install-app.sh)"
```

Esse é o app. Sem Homebrew, sem Xcode. macOS 13 ou posterior. Na primeira execução ele pergunta onde deve morar — barra de menus, ícone do Dock ou barra flutuante — e dá para mudar pelo menu dele a qualquer momento.

Windows (PowerShell — Windows 10/11, `.exe` nativo único, bandeja do sistema / barra de tarefas / barra flutuante):

```powershell
irm https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/install.ps1 | iex
```

## Um único item na barra de menus

Claude, Codex e Gemini dividem um item, separados por um traço fino. As barras são estilo bateria: **a parte preenchida é a capacidade restante** e a cauda pontilhada é o que já foi gasto. As porcentagens também são do restante.

```text
5h ███░·  1w ██░░·  │  5h ████·  1w ███░·  │  5h ████·  1w ███░·
└──── Claude ────┘     └───── Codex ─────┘     └──── Gemini ────┘
```

A barra de menus é desenhada como imagem vetorial para que cada serviço mantenha sua cor dentro de um mesmo item. Caso não seja possível, usa-se texto simples automaticamente.

As três paletas usam cores saturadas e de alto contraste: Claude usa laranja, Codex ciano e Gemini verde-esmeralda. Com 11–30% restante, o aviso mistura laranja; com 10% ou menos, o estado crítico mistura vermelho vivo. Codex mantém azul forte nas duas misturas:

| Estágio | Uso | Claude | Codex | Gemini |
|---|---:|---|---|---|
| normal | 0–69% usado | ![#C66D28](assets/colors/claude-healthy.svg) `#C66D28` | ![#1A8BA6](assets/colors/codex-healthy.svg) `#1A8BA6` | ![#158F6A](assets/colors/gemini-healthy.svg) `#158F6A` |
| aviso | 70–89% usado | ![#B65A1E](assets/colors/claude-warning.svg) `#B65A1E` | ![#52768A](assets/colors/codex-warning.svg) `#52768A` | ![#5E7B3A](assets/colors/gemini-warning.svg) `#5E7B3A` |
| crítico | 90–100% usado | ![#C52E22](assets/colors/claude-critical.svg) `#C52E22` | ![#783F78](assets/colors/codex-critical.svg) `#783F78` | ![#8C3B5A](assets/colors/gemini-critical.svg) `#8C3B5A` |

## Configurações

Abra o menu e escolha **⚙ Display settings**. O painel permanece aberto com seletores estilo macOS/iOS e botão **Save**, para alterar várias opções em sequência sem fechar após cada clique.

A interface do aplicativo está disponível somente em inglês. Esta documentação do GitHub continua disponível em 14 idiomas.

| Ajuste | Efeito |
|---|---|
| **Claude** (`ON` / `OFF`) | Mostrar ou ocultar o Claude totalmente (aplica-se a `5h` e `1w`) |
| **Claude `5h`** + **`%`** | Mostrar ou ocultar a janela de 5 horas e sua porcentagem |
| **Claude `1w`** + **`%`** | Mostrar ou ocultar a janela de 1 semana (7d) e sua porcentagem |
| **Codex** (`ON` / `OFF`) | Mostrar ou ocultar o Codex totalmente (aplica-se a `5h` e `1w`) |
| **Codex `5h`** + **`%`** | Mostrar ou ocultar a janela de 5 horas (Codex 5h) e sua porcentagem |
| **Codex `1w`** + **`%`** | Mostrar ou ocultar a janela de 1 semana (Codex 7d) e sua porcentagem |
| **Gemini** (`ON` / `OFF`) | Mostrar ou ocultar o Gemini totalmente (aplica-se a `5h` e `1w`) |
| **Gemini `5h`** + **`%`** | Mostrar ou ocultar a janela de 5 horas (`5h`) e sua porcentagem |
| **Gemini `1w`** + **`%`** | Mostrar ou ocultar a janela de 1 semana (`1w` / 7d) e sua porcentagem |
| **Posicionamento** (`Menu bar` / `Dock icon` / `Floating bar`) | Escolher qualquer combinação dos três locais de exibição |
| **Intervalo de atualização** (`1m` / `3m` / `5m`) | 1 minuto, 3 minutos ou 5 minutos |

As janelas são sempre exibidas na ordem **`5h` → `1w`**. Ao desativar um serviço principal (`Claude`, `Codex` ou `Gemini`), suas janelas `5h` e `1w` também são desativadas; clicar em **Save** ou **Refresh now** ignora imediatamente o cache local (`--force`) para leituras ao vivo. As configurações ficam em `~/.cache/claude-codex-bar/` e sobrevivem a atualizações.

O aplicativo verifica o GitHub Releases automaticamente a cada 15 minutos e atualiza em segundo plano quando uma nova versão é publicada.

## O app — escolha onde ele mora

A barra de menus nem sempre está disponível. Em alguns Macs o item de status é
colocado fora da tela e nunca é desenhado, e ao lado do notch pode simplesmente
não haver espaço. O app coloca os mesmos medidores onde você escolher.

| Lugar | O que é |
|---|---|
| **Barra de menus** | O item de status do próprio app, em uma linha |
| **Ícone do Dock** | O ícone do Dock vira o medidor. Não ocupa nada da tela |
| **Barra flutuante** | Uma barra pequena sempre à frente. Arraste para onde quiser |

Os três são independentes — ligue a combinação que preferir. Clique com o botão
direito na barra, no ícone do Dock ou no item da barra de menus para abrir as
configurações: cada serviço ligado ou não, porcentagens, onde ele mora e
**Details…** para o painel com os tempos de recuperação.

Desligar um medidor devolve a largura: o item encolhe até caber no que sobrou, e a barra de menus fica com a diferença.

Uma seta laranja indica que há uma atualização esperando. **Update to vX.Y.Z**, no mesmo menu, instala na hora.

Uma linha, sem Xcode. macOS 13 ou posterior.

```bash
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/install-app.sh)"
```

O app é assinado e notarizado pela Apple, então abre direto depois do download — sem aviso e sem clique com o botão direito.

Ou rode a partir do código-fonte, o que exige Xcode:

```bash
git clone https://github.com/taka-avantgarde/ai-usage-barometer.git
cd ai-usage-barometer/app && swift run
```

## Fontes de dados

**Claude** é lido do endpoint OAuth `api.anthropic.com/api/oauth/usage`, com o token que o Claude Code já guarda nas Chaves do macOS (`Claude Code-credentials`, ou `~/.claude/.credentials.json`). Nada é escrito nesses locais e o token só sai do Mac na requisição à Anthropic. Na primeira execução, escolha **Sempre permitir**.

Os resultados ficam em cache durante o intervalo, então o endpoint é consultado no máximo uma vez por intervalo. Se falhar, a última leitura válida permanece.

**Codex** é lido a partir do auxiliar local `codex-usage.sh` colocado em `.ai-usage-barometer/`. Ele rastreia as janelas de `5h` e `1w` (`7d`) na ordem `5h → 1w` (mesmo quando a janela de 5 horas ainda não tiver sido consumida).

**Gemini** é lido a partir do auxiliar local `gemini-usage.sh` empacotado com o aplicativo. Ele suporta Antigravity 2.x Desktop (`~/.gemini/antigravity/daemon/*.json`) e Antigravity IDE (modelos Gemini 4 e 3.8), lendo com segurança as janelas `5h` e `1w` na ordem `5h → 1w` via Connect RPC (`RetrieveUserQuotaSummary` / `GetUserStatus`), SQLite (`state.vscdb`) e cache atômico, sem chamadas de API externas ou gravação de credenciais.

## Solução de problemas

**Aparece um aviso do Claude.** Abra o menu suspenso para ver o motivo. *Sign in to Claude Code again* significa que o token OAuth expirou — reautentique pela CLI do Claude Code ou pela extensão do IDE. **Não é o app de desktop Claude**: entrar no Claude.app não renova esse token. *Rate limited* se resolve sozinho; o aplicativo aguarda 15 minutos e mostra o tempo restante.

**Aparece um aviso do Codex.** O auxiliar está ausente ou o Codex ainda não gerou dados. Reexecute o instalador e use o Codex CLI uma vez.

**O Gemini mostra um aviso.** O Antigravity ainda não foi iniciado ou o auxiliar local aguarda dados. Inicie o Antigravity Desktop ou o Antigravity IDE.

**As cores diferem entre a barra e o menu.** O macOS pode tratar uma barra translúcida como clara enquanto os menus são escuros. O aplicativo renderiza medidores Retina 2x nativos sobre um fundo carvão escuro `#20252B` para manter cores consistentes em qualquer papel de parede.

## Desinstalar

```bash
curl -fsSL https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/uninstall.sh | bash
```

Windows (PowerShell):

```powershell
irm https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/uninstall.ps1 | iex
```

## Licença

[MIT](LICENSE) © 2026 Takayuki Miyano · Atlas Associates Inc.
