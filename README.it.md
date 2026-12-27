🇬🇧 [English](README.md) · 🇯🇵 [日本語](README.ja.md) · 🇪🇸 [Español](README.es.md) · 🇸🇦 [العربية](README.ar.md) · 🇫🇷 [Français](README.fr.md) · 🇩🇪 [Deutsch](README.de.md) · 🇨🇳 [简体中文](README.zh.md) · 🇰🇷 [한국어](README.ko.md) · 🇧🇷 [Português](README.pt.md) · 🇳🇱 [Nederlands](README.nl.md) · 🇮🇹 Italiano · 🇻🇳 [Tiếng Việt](README.vi.md) · 🇮🇩 [Bahasa Indonesia](README.id.md) · 🇹🇭 [ไทย](README.th.md)

# 🎚️ AI Usage Barometer

**Monitora Claude, Codex e Gemini a colpo d'occhio in tempo reale su 3 superfici Mac: barra dei menu, icona del Dock e barra fluttuante.**

| Servizio IA | Colore | Fonti supportate |
|:---|:---|:---|
| **Claude** | ![#C66D28](assets/colors/claude-healthy.svg) `#C66D28` | Claude Code (API di utilizzo OAuth & Portachiavi) |
| **Codex** | ![#1A8BA6](assets/colors/codex-healthy.svg) `#1A8BA6` | Codex CLI e token web (`5h` & `1w`) |
| **Gemini** | ![#158F6A](assets/colors/gemini-healthy.svg) `#158F6A` | Google Antigravity Desktop & IDE (`5h` & `1w`) |

<img src="assets/hero.svg" alt="AI Usage Barometer nella barra dei menu, nell'icona del Dock e in una barra fluttuante" width="725">

## ⚡ Installazione — incolla questa riga nel Terminale

```bash
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/install-app.sh)"
```

Questa è l'app. Niente Homebrew, niente Xcode. macOS 13 o successivo. Al primo avvio chiede dove vuole abitare — barra dei menu, icona del Dock o barra fluttuante — e dal suo menu si cambia idea quando si vuole.

Windows (PowerShell — Windows 10/11, `.exe` nativo singolo, area di notifica / barra delle applicazioni / barra mobile):

```powershell
irm https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/install.ps1 | iex
```

## Un solo elemento nella barra dei menu

Claude, Codex e Gemini condividono un elemento, separati da una linea sottile. Le barre sono in stile batteria: **la parte piena è la capacità rimasta**, la coda punteggiata è ciò che è stato consumato. Anche le percentuali indicano il residuo.

```text
5h ███░·  1w ██░░·  │  5h ████·  1w ███░·  │  5h ████·  1w ███░·
└──── Claude ────┘     └───── Codex ─────┘     └──── Gemini ────┘
```

La barra dei menu è disegnata come immagine vettoriale, così ogni servizio mantiene il proprio colore in un unico elemento. Altrimenti si passa automaticamente al testo semplice.

Tutte e tre le palette usano colori saturi e ad alto contrasto: Claude usa l’arancione, Codex il ciano e Gemini il verde smeraldo. Con l’11–30% rimanente, l’avviso incorpora arancione; con il 10% o meno, lo stato critico incorpora rosso vivo. Codex mantiene una forte componente blu in entrambe le miscele:

| Fase | Uso | Claude | Codex | Gemini |
|---|---:|---|---|---|
| normale | 0–69% usato | ![#C66D28](assets/colors/claude-healthy.svg) `#C66D28` | ![#1A8BA6](assets/colors/codex-healthy.svg) `#1A8BA6` | ![#158F6A](assets/colors/gemini-healthy.svg) `#158F6A` |
| attenzione | 70–89% usato | ![#B65A1E](assets/colors/claude-warning.svg) `#B65A1E` | ![#52768A](assets/colors/codex-warning.svg) `#52768A` | ![#5E7B3A](assets/colors/gemini-warning.svg) `#5E7B3A` |
| critico | 90–100% usato | ![#C52E22](assets/colors/claude-critical.svg) `#C52E22` | ![#783F78](assets/colors/codex-critical.svg) `#783F78` | ![#8C3B5A](assets/colors/gemini-critical.svg) `#8C3B5A` |

## Impostazioni

Apri il menu e scegli **⚙ Display settings**. Il pannello resta aperto con interruttori stile macOS/iOS e pulsante **Save**, così puoi modificare più opzioni di seguito senza riaprirlo dopo ogni clic.

L’interfaccia dell’app è disponibile solo in inglese. Questa documentazione GitHub resta disponibile in 14 lingue.

| Impostazione | Effetto |
|---|---|
| **Claude** (`ON` / `OFF`) | Mostra o nascondi Claude completamente (si applica a `5h` e `1w`) |
| **Claude `5h`** + **`%`** | Mostra o nascondi la finestra di 5 ore e la sua percentuale |
| **Claude `1w`** + **`%`** | Mostra o nascondi la finestra di 1 settimana (7d) e la sua percentuale |
| **Codex** (`ON` / `OFF`) | Mostra o nascondi Codex completamente (si applica a `5h` e `1w`) |
| **Codex `5h`** + **`%`** | Mostra o nascondi la finestra di 5 ore (Codex 5h) e la sua percentuale |
| **Codex `1w`** + **`%`** | Mostra o nascondi la finestra di 1 settimana (Codex 7d) e la sua percentuale |
| **Gemini** (`ON` / `OFF`) | Mostra o nascondi Gemini completamente (si applica a `5h` e `1w`) |
| **Gemini `5h`** + **`%`** | Mostra o nascondi la finestra di 5 ore (`5h`) e la sua percentuale |
| **Gemini `1w`** + **`%`** | Mostra o nascondi la finestra di 1 settimana (`1w` / 7d) e la sua percentuale |
| **Posizionamento** (`Menu bar` / `Dock icon` / `Floating bar`) | Scegli una combinazione qualsiasi delle tre posizioni di visualizzazione |
| **Intervallo di aggiornamento** (`1m` / `3m` / `5m`) | 1 minuto, 3 minuti o 5 minuti |

Le finestre sono sempre mostrate nell’ordine **`5h` → `1w`**. Disattivando un servizio principale (`Claude`, `Codex` o `Gemini`), anche le relative finestre `5h` e `1w` vengono disattivate; facendo clic su **Save** o **Refresh now** si ignora immediatamente la cache locale (`--force`) per letture in tempo reale. Le impostazioni sono salvate in `~/.cache/claude-codex-bar/` e sopravvivono agli aggiornamenti.

L'app controlla automaticamente GitHub Releases ogni 15 minuti e si aggiorna in background quando viene pubblicata una nuova versione.

## L'app — scegli dove abita

La barra dei menu non è sempre disponibile. Su alcuni Mac l'elemento di stato
viene collocato fuori dallo schermo e non viene mai disegnato, e accanto al
notch può semplicemente non esserci spazio. L'app mette gli stessi indicatori
dove decidi tu.

| Posto | Che cos'è |
|---|---|
| **Barra dei menu** | L'elemento di stato dell'app stessa, su una riga |
| **Icona del Dock** | L'icona del Dock diventa l'indicatore. Non occupa schermo |
| **Barra fluttuante** | Una piccola barra sempre in primo piano. Trascinala dove vuoi |

I tre sono indipendenti: attiva la combinazione che preferisci. Fai clic destro
sulla barra, sull'icona del Dock o sull'elemento della barra dei menu per le
impostazioni: ogni servizio attivo o no, le percentuali, dove abita e
**Details…** per il pannello con i tempi di recupero.

Spegnere un indicatore restituisce la larghezza: l'elemento si stringe su quel che resta, e la barra dei menu si tiene la differenza.

Una freccia arancione segnala un aggiornamento in attesa. **Update to vX.Y.Z**, nello stesso menu, lo installa sul posto.

Una riga sola, senza Xcode. macOS 13 o successivo.

```bash
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/install-app.sh)"
```

L'app è firmata e autenticata da Apple, quindi si apre subito dopo il download: nessun avviso, nessun clic destro.

Oppure eseguila dai sorgenti, e in quel caso serve Xcode:

```bash
git clone https://github.com/taka-avantgarde/ai-usage-barometer.git
cd ai-usage-barometer/app && swift run
```

## Origini dei dati

**Claude** viene letto dall’endpoint OAuth `api.anthropic.com/api/oauth/usage`, con il token che Claude Code salva già nel portachiavi di macOS (`Claude Code-credentials`, altrimenti `~/.claude/.credentials.json`). Non vi si scrive nulla e il token lascia il Mac solo nella richiesta ad Anthropic. Al primo avvio scegli **Consenti sempre**.

I risultati sono memorizzati per la durata dell’intervallo, quindi l’endpoint viene interrogato al massimo una volta per intervallo. Se un aggiornamento fallisce, resta l’ultimo valore valido.

**Codex** viene letto dall'helper locale `codex-usage.sh` posizionato in `.ai-usage-barometer/`. Monitora sia le finestre di `5h` che di `1w` (`7d`) nell'ordine `5h → 1w` (anche quando la finestra di 5 ore non è stata ancora consumata).

**Gemini** viene letto dall'helper locale `gemini-usage.sh` fornito con l'app. Supporta Antigravity 2.x Desktop (`~/.gemini/antigravity/daemon/*.json`) e Antigravity IDE (modelli Gemini 4 e 3.8), leggendo in modo sicuro le finestre `5h` e `1w` nell'ordine `5h → 1w` tramite Connect RPC (`RetrieveUserQuotaSummary` / `GetUserStatus`), SQLite (`state.vscdb`) e cache atomica, senza chiamate API esterne o scrittura di credenziali.

## Risoluzione dei problemi

**Compare un avviso di Claude.** Apri il menu a tendina per vedere il motivo. *Sign in to Claude Code again* significa che il token OAuth è scaduto — accedi di nuovo tramite la CLI di Claude Code o l’estensione IDE. **Non è l’app desktop Claude**: accedere a Claude.app non rinnova questo token. *Rate limited* si risolve da solo; l'app attende 15 minuti e mostra il tempo rimanente.

**Compare un avviso di Codex.** L’helper manca o Codex non ha ancora prodotto dati. Riesegui l’installer e usa Codex CLI una volta.

**Gemini mostra un avviso.** Antigravity non è ancora stato avviato o l'helper locale è in attesa di dati. Avvia Antigravity Desktop o Antigravity IDE.

**I colori differiscono tra barra e menu.** macOS può trattare una barra traslucida come chiara mentre i menu sono scuri. L'app esegue il rendering Retina 2x nativo su uno sfondo antracite `#20252B` per mantenere colori fedeli su qualsiasi sfondo.

## Disinstallazione

```bash
curl -fsSL https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/uninstall.sh | bash
```

Windows (PowerShell):

```powershell
irm https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/uninstall.ps1 | iex
```

## Licenza

[MIT](LICENSE) © 2026 Takayuki Miyano · Atlas Associates Inc.
