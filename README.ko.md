🇬🇧 [English](README.md) · 🇯🇵 [日本語](README.ja.md) · 🇪🇸 [Español](README.es.md) · 🇸🇦 [العربية](README.ar.md) · 🇫🇷 [Français](README.fr.md) · 🇩🇪 [Deutsch](README.de.md) · 🇨🇳 [简体中文](README.zh.md) · 🇰🇷 한국어 · 🇧🇷 [Português](README.pt.md) · 🇳🇱 [Nederlands](README.nl.md) · 🇮🇹 [Italiano](README.it.md) · 🇻🇳 [Tiếng Việt](README.vi.md) · 🇮🇩 [Bahasa Indonesia](README.id.md) · 🇹🇭 [ไทย](README.th.md)

# 🎚️ AI Usage Barometer

**Claude, Codex, Gemini의 남은 사용량을 한눈에 확인. Mac의 3곳(메뉴 막대, Dock 아이콘, 플로팅 바)에서 실시간 표시.**

| AI 서비스 | 색상 | 지원 소스 |
|:---|:---|:---|
| **Claude** | ![#C66D28](assets/colors/claude-healthy.svg) `#C66D28` | Claude Code (OAuth 사용량 API 및 키체인) |
| **Codex** | ![#1A8BA6](assets/colors/codex-healthy.svg) `#1A8BA6` | Codex CLI 및 웹 토큰 (`5h` & `1w`) |
| **Gemini** | ![#158F6A](assets/colors/gemini-healthy.svg) `#158F6A` | Google Antigravity Desktop & IDE (`5h` & `1w`) |

<img src="assets/hero.svg" alt="메뉴 막대, Dock 아이콘, 플로팅 바에 표시된 AI Usage Barometer" width="725">

## ⚡ 설치 — 이 한 줄을 터미널에 붙여넣기

```bash
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/install-app.sh)"
```

이것이 앱 버전입니다. Homebrew도 Xcode도 필요 없습니다. macOS 13 이상. 처음 실행하면 어디에 둘지(메뉴 막대, Dock 아이콘, 플로팅 바) 묻고, 이후에는 메뉴에서 언제든 바꿀 수 있습니다.

Windows (PowerShell — Windows 10/11, 단일 `.exe` 네이티브 앱, 시스템 트레이 / 작업 표시줄 / 플로팅 바):

```powershell
irm https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/install.ps1 | iex
```

## 메뉴 막대 항목은 하나

Claude, Codex, Gemini가 얇은 구분선을 사이에 두고 한 항목을 공유합니다. 막대는 배터리 방식으로 **채워진 부분이 남은 용량**, 점으로 표시된 꼬리가 사용한 양입니다. 퍼센트도 남은 양입니다.

```text
5h ███░·  1w ██░░·  │  5h ████·  1w ███░·  │  5h ████·  1w ███░·
└──── Claude ────┘     └───── Codex ─────┘     └──── Gemini ────┘
```

메뉴 막대는 벡터 이미지로 그려지므로 한 항목 안에서 서비스별 색을 유지합니다. 불가능한 환경에서는 자동으로 텍스트로 전환됩니다.

세 가지 팔레트 모두 채도와 대비가 높은 색을 사용합니다. Claude는 오렌지, Codex는 시안, Gemini는 에메랄드 그린을 사용합니다. 잔여량이 11–30%이면 경고색에 오렌지가, 10% 이하이면 위험색에 선명한 빨강이 섞입니다. Codex는 두 혼합색 모두 파랑을 강하게 유지합니다:

| 단계 | 사용량 | Claude | Codex | Gemini |
|---|---:|---|---|---|
| 정상 | 0–69% 사용 | ![#C66D28](assets/colors/claude-healthy.svg) `#C66D28` | ![#1A8BA6](assets/colors/codex-healthy.svg) `#1A8BA6` | ![#158F6A](assets/colors/gemini-healthy.svg) `#158F6A` |
| 경고 | 70–89% 사용 | ![#B65A1E](assets/colors/claude-warning.svg) `#B65A1E` | ![#52768A](assets/colors/codex-warning.svg) `#52768A` | ![#5E7B3A](assets/colors/gemini-warning.svg) `#52768A` |
| 위험 | 90–100% 사용 | ![#C52E22](assets/colors/claude-critical.svg) `#C52E22` | ![#783F78](assets/colors/codex-critical.svg) `#783F78` | ![#8C3B5A](assets/colors/gemini-critical.svg) `#8C3B5A` |

## 설정

막대를 우클릭해 **⚙ Display settings**를 엽니다. 설정 패널은 계속 열린 상태로 유지되며 macOS/iOS 스타일 토글 스위치와 **Save** 버튼으로 여러 옵션을 한 번에 편리하게 바꿀 수 있습니다.

앱 화면은 영어로만 표시됩니다. 이 GitHub 문서는 계속 14개 언어로 제공합니다.

| 설정 | 효과 |
|---|---|
| **Claude** (`ON` / `OFF`) | Claude 전체 표시/숨김 (`5h` 및 `1w`에 연동) |
| **Claude `5h`** + **`%`** | 5시간 윈도우 및 백분율 표시/숨김 |
| **Claude `1w`** + **`%`** | 1주일(7d) 윈도우 및 백분율 표시/숨김 |
| **Codex** (`ON` / `OFF`) | Codex 전체 표시/숨김 (`5h` 및 `1w`에 연동) |
| **Codex `5h`** + **`%`** | 5시간 윈도우(Codex 5h) 및 백분율 표시/숨김 |
| **Codex `1w`** + **`%`** | 1주일 윈도우(Codex 7d) 및 백분율 표시/숨김 |
| **Gemini** (`ON` / `OFF`) | Gemini 전체 표시/숨김 (`5h` 및 `1w`에 연동) |
| **Gemini `5h`** + **`%`** | 5시간 윈도우(`5h`) 및 백분율 표시/숨김 |
| **Gemini `1w`** + **`%`** | 1주일 윈도우(`1w` / 7d) 및 백분율 표시/숨김 |
| **표시 위치** (`Menu bar` / `Dock icon` / `Floating bar`) | 세 가지 표시 위치의 모든 조합 선택 가능 |
| **새로고침 간격** (`1m` / `3m` / `5m`) | 1분, 3분 또는 5분 |

모든 윈도우는 항상 **`5h` → `1w`** 순서로 표시됩니다. 상위 서비스(`Claude`, `Codex`, `Gemini`)를 끄면 하위 `5h`·`1w`도 함께 꺼지고 조회가 중단되며, **Save** 또는 **Refresh now**를 누르면 로컬 캐시 TTL을 즉시 우회(`--force`)하여 실시간 데이터를 가져옵니다. 설정은 `~/.cache/claude-codex-bar/`에 저장되어 업데이트 후에도 유지됩니다.

앱은 15분마다 GitHub Releases를 자동으로 확인하고 새 버전이 출시되면 백그라운드에서 자동으로 업데이트됩니다.

## 앱 버전 — 어디에 둘지 고르세요

메뉴 막대를 늘 쓸 수 있는 것은 아닙니다. 어떤 Mac에서는 상태 항목이 화면 밖에
놓여 전혀 그려지지 않고, 노치 옆에는 아예 자리가 없을 수도 있습니다. 앱은 같은
게이지를 원하는 곳에 둡니다.

| 위치 | 설명 |
|---|---|
| **메뉴 막대** | 앱 자체의 상태 항목. 한 줄 표시 |
| **Dock 아이콘** | Dock 아이콘 자체가 게이지가 됩니다. 화면을 전혀 쓰지 않습니다 |
| **플로팅 바** | 항상 맨 앞에 있는 작은 바. 원하는 곳으로 끌어다 놓으세요 |

세 가지는 서로 독립적이라 어떤 조합이든 켤 수 있습니다. 바나 Dock 아이콘,
메뉴 막대 항목을 오른쪽 클릭하면 설정이 열립니다. 서비스별 표시 여부,
퍼센트, 표시 위치, 그리고 **Details…** 로 회복 시간이 있는 패널을 엽니다.

게이지를 끄면 그만큼 폭이 줄어듭니다. 남은 내용에 딱 맞게 좁아지므로, 그 차이는 메뉴 막대가 가져갑니다.

주황색 위쪽 화살표는 업데이트가 기다리고 있다는 뜻입니다. 같은 메뉴의 **Update to vX.Y.Z** 로 그 자리에서 설치됩니다.

한 줄이면 됩니다. Xcode는 필요 없습니다. macOS 13 이상.

```bash
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/install-app.sh)"
```

앱은 Apple의 서명과 공증을 거쳤으므로, 내려받아 그대로 열 수 있습니다. 경고도 오른쪽 클릭도 필요 없습니다.

소스에서 실행할 수도 있습니다. 이쪽은 Xcode가 필요합니다:

```bash
git clone https://github.com/taka-avantgarde/ai-usage-barometer.git
cd ai-usage-barometer/app && swift run
```

## 데이터 출처

**Claude**는 OAuth 사용량 엔드포인트 `api.anthropic.com/api/oauth/usage`에서 읽습니다. 인증에는 Claude Code가 macOS 키체인 `Claude Code-credentials`(없으면 `~/.claude/.credentials.json`)에 저장해 둔 토큰을 사용합니다. 두 위치에 쓰지 않으며, 토큰은 Anthropic 요청 외에는 Mac을 벗어나지 않습니다. 첫 실행 시 **항상 허용**을 선택하세요.

결과는 새로고침 간격 동안 캐시되므로 간격당 최대 한 번만 조회합니다. 실패해도 마지막 정상 값이 그대로 표시됩니다.

**Codex**는 설치 프로그램이 `.ai-usage-barometer/`에 배치하는 로컬 도우미 `codex-usage.sh`에서 읽습니다. 5시간 버스트 윈도우가 아직 사용되지 않은 경우에도 항상 `5h → 1w` 순서로 `5h` 및 `1w` (`7d`) 윈도우를 모두 추적합니다.

**Gemini**는 앱에 번들된 로컬 도우미 `gemini-usage.sh`에서 읽습니다. Antigravity 2.x Desktop(`~/.gemini/antigravity/daemon/*.json`) 및 Antigravity IDE(Gemini 4 & 3.8 모델)를 모두 지원하며, 외부 API 호출이나 자격 증명 쓰기 없이 Connect RPC (`RetrieveUserQuotaSummary` / `GetUserStatus`), SQLite (`state.vscdb`), 원자적 캐시 폴백을 통해 항상 `5h → 1w` 순서로 `5h` 및 `1w` 윈도우를 안전하게 가져옵니다.

## 문제 해결

**Claude 경고가 표시됨** — 드롭다운을 열어 원인을 확인하세요. *Sign in to Claude Code again*은 OAuth 토큰이 만료되었다는 뜻으로, Claude Code CLI나 IDE 확장에서 다시 로그인해야 합니다. **Claude 데스크톱 앱이 아닙니다**: Claude.app에 로그인해도 이 토큰은 갱신되지 않습니다. *Rate limited*는 시간이 지나면 자동으로 해소됩니다. 앱이 15분 대기하며 남은 시간을 표시합니다.

**Codex 경고가 표시됨** — 헬퍼가 없거나 Codex 데이터가 아직 없습니다. 설치 프로그램을 다시 실행하고 Codex CLI를 한 번 사용하세요.

**Gemini에 경고가 표시됨** — Antigravity가 아직 실행되지 않았거나 로컬 헬퍼가 데이터를 기다리는 중입니다. Antigravity Desktop 또는 Antigravity IDE를 실행하세요.

**메뉴 막대와 드롭다운의 색이 다름** — macOS는 반투명 메뉴 막대를 밝게 처리할 수 있습니다. 앱은 다크 차콜 `#20252B` 배경 위에 네이티브 Retina 2x 렌더링을 수행하므로 밝은 배경화면과 어두운 배경화면 모두에서 선명한 고유 색상을 유지합니다.

## 제거

```bash
curl -fsSL https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/uninstall.sh | bash
```

Windows (PowerShell):

```powershell
irm https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/uninstall.ps1 | iex
```

## 라이선스

[MIT](LICENSE) © 2026 Takayuki Miyano · Atlas Associates Inc.
