🇬🇧 [English](README.md) · 🇯🇵 [日本語](README.ja.md) · 🇪🇸 [Español](README.es.md) · 🇸🇦 [العربية](README.ar.md) · 🇫🇷 [Français](README.fr.md) · 🇩🇪 [Deutsch](README.de.md) · 🇨🇳 简体中文 · 🇰🇷 [한국어](README.ko.md) · 🇧🇷 [Português](README.pt.md) · 🇳🇱 [Nederlands](README.nl.md) · 🇮🇹 [Italiano](README.it.md) · 🇻🇳 [Tiếng Việt](README.vi.md) · 🇮🇩 [Bahasa Indonesia](README.id.md) · 🇹🇭 [ไทย](README.th.md)

# 🎚️ AI Usage Barometer

**一目了然实时掌握 Claude、Codex 与 Gemini 的用量，Mac 上的 3 处显示：菜单栏、Dock 图标与浮动条。**

| AI 服务 | 颜色 | 支持来源 |
|:---|:---|:---|
| **Claude** | ![#C66D28](assets/colors/claude-healthy.svg) `#C66D28` | Claude Code（OAuth 用量 API 与钥匙串） |
| **Codex** | ![#1A8BA6](assets/colors/codex-healthy.svg) `#1A8BA6` | Codex CLI 与网页 Token（`5h` 与 `1w`） |
| **Gemini** | ![#158F6A](assets/colors/gemini-healthy.svg) `#158F6A` | Google Antigravity Desktop & IDE（`5h` 与 `1w`） |

<img src="assets/hero.svg" alt="菜单栏、Dock 图标与浮动条上的 AI Usage Barometer" width="725">

## ⚡ 安装 — 把这一行粘贴到终端

```bash
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/install-app.sh)"
```

这就是应用版。不需要 Homebrew，不需要 Xcode。macOS 13 及以上。首次运行时会问你希望它待在哪里——菜单栏、Dock 图标或浮动条——之后随时可以在它的菜单里改。

Windows（PowerShell — Windows 10/11，原生单文件 `.exe`，系统托盘 / 任务栏图标 / 悬浮条）:

```powershell
irm https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/install.ps1 | iex
```

## 菜单栏只占一项

Claude、Codex 与 Gemini 共用一项，中间以细线分隔。进度条为电量式：**填充部分是剩余额度**，点状部分是已消耗。百分比同样表示剩余。

```text
5h ███░·  1w ██░░·  │  5h ████·  1w ███░·  │  5h ████·  1w ███░·
└──── Claude ────┘     └───── Codex ─────┘     └──── Gemini ────┘
```

菜单栏以矢量图绘制，因此同一项内每个服务都能保留各自的颜色。无法绘制时会自动改用纯文本。

三套配色均采用高饱和度、高对比度颜色：Claude 使用橙色，Codex 使用青色，Gemini 使用翡翠绿。剩余 11–30% 时警告色混入橙色；剩余 10% 或更少时紧张色混入鲜红色。Codex 在两种混色中都保留清晰的蓝色调：

| 阶段 | 使用量 | Claude | Codex | Gemini |
|---|---:|---|---|---|
| 正常 | 0–69% 已用 | ![#C66D28](assets/colors/claude-healthy.svg) `#C66D28` | ![#1A8BA6](assets/colors/codex-healthy.svg) `#1A8BA6` | ![#158F6A](assets/colors/gemini-healthy.svg) `#158F6A` |
| 警告 | 70–89% 已用 | ![#B65A1E](assets/colors/claude-warning.svg) `#B65A1E` | ![#52768A](assets/colors/codex-warning.svg) `#52768A` | ![#5E7B3A](assets/colors/gemini-warning.svg) `#5E7B3A` |
| 紧张 | 90–100% 已用 | ![#C52E22](assets/colors/claude-critical.svg) `#C52E22` | ![#783F78](assets/colors/codex-critical.svg) `#783F78` | ![#8C3B5A](assets/colors/gemini-critical.svg) `#8C3B5A` |

## 设置

右键进度条（或选择 **⚙ Display settings**）。设置面板会保持打开，提供 macOS/iOS 风格的开关与 **Save** 按钮，可连续修改多个选项而无需每次点击后重新打开。

应用界面仅使用英语显示。本 GitHub 文档仍提供 14 种语言版本。

| 设置项 | 作用 |
|---|---|
| **Claude** (`ON` / `OFF`) | 完全显示或隐藏 Claude（级联至 `5h` 和 `1w`） |
| **Claude `5h`** + **`%`** | 显示或隐藏 5 小时窗口及其百分比 |
| **Claude `1w`** + **`%`** | 显示或隐藏 1 周 (7d) 窗口及其百分比 |
| **Codex** (`ON` / `OFF`) | 完全显示或隐藏 Codex（级联至 `5h` 和 `1w`） |
| **Codex `5h`** + **`%`** | 显示或隐藏 5 小时窗口 (Codex 5h) 及其百分比 |
| **Codex `1w`** + **`%`** | 显示或隐藏 1 周窗口 (Codex 7d) 及其百分比 |
| **Gemini** (`ON` / `OFF`) | 完全显示或隐藏 Gemini（级联至 `5h` 和 `1w`） |
| **Gemini `5h`** + **`%`** | 显示或隐藏 5 小时窗口 (`5h`) 及其百分比 |
| **Gemini `1w`** + **`%`** | 显示或隐藏 1 周窗口 (`1w` / 7d) 及其百分比 |
| **显示位置** (`Menu bar` / `Dock icon` / `Floating bar`) | 自由选择三种显示位置的任意组合 |
| **刷新间隔** (`1m` / `3m` / `5m`) | 1 分钟、3 分钟或 5 分钟 |

所有窗口始终按 **`5h` → `1w`** 顺序排列。关闭父开关（`Claude`、`Codex` 或 `Gemini`）会同时关闭旗下的 `5h` 与 `1w` 并停止数据拉取；点击 **Save** 或 **Refresh now** 会立即绕过本地缓存 TTL（`--force`）实时刷新。设置保存在 `~/.cache/claude-codex-bar/`，升级后自动保留。

应用每 15 分钟自动检查一次 GitHub Releases，并在发布新版本时在后台无感自动更新。

## 应用版 —— 自己选择它待在哪里

菜单栏并非总是可用。在某些 Mac 上状态项会被放到屏幕之外、根本不会绘制，而在
刘海旁边可能压根没有空间。应用版把同样的仪表放到你选择的位置。

| 位置 | 说明 |
|---|---|
| **菜单栏** | 应用自己的状态项，单行显示 |
| **Dock 图标** | Dock 图标本身就是仪表。不占用任何屏幕空间 |
| **浮动条** | 始终置顶的小条。可拖到任意位置 |

三者相互独立，任意组合都可以。右键点击浮动条、Dock 图标或菜单栏项即可打开
设置：各服务的显示开关、百分比、显示位置，以及 **Details…** 打开带恢复时间
的面板。

关掉某个仪表就会把宽度还回来：项目会收缩到正好容纳剩下的内容，省下的宽度留给菜单栏。

橙色向上箭头表示有更新，同一个菜单里的 **Update to vX.Y.Z** 会就地完成安装。

一行安装，无需 Xcode。macOS 13 及以上。

```bash
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/install-app.sh)"
```

应用已通过 Apple 的签名与公证，下载后可直接打开，不会有警告，也不需要右键。

也可以从源码运行，这需要 Xcode：

```bash
git clone https://github.com/taka-avantgarde/ai-usage-barometer.git
cd ai-usage-barometer/app && swift run
```

## 数据来源

**Claude** 读取 OAuth 用量端点 `api.anthropic.com/api/oauth/usage`，使用 Claude Code 已保存在 macOS 钥匙串 `Claude Code-credentials`（或 `~/.claude/.credentials.json`）中的令牌。不会写入这两处，令牌除发往 Anthropic 的请求外不会离开本机。首次运行请选择 **始终允许**。

结果会在刷新间隔内缓存，因此每个间隔最多请求一次。若刷新失败，将继续显示上一次的正常数值。

**Codex** 从安装在 `.ai-usage-barometer/` 中的本地辅助脚本 `codex-usage.sh` 读取。它按 `5h → 1w` 顺序同时追踪 `5h` 和 `1w` (`7d`) 两个窗口（即使 5 小时突发窗口尚未被使用）。

**Gemini** 从应用自带的本地辅助脚本 `gemini-usage.sh` 读取。它同时支持 Antigravity 2.x Desktop（`~/.gemini/antigravity/daemon/*.json`）和 Antigravity IDE（覆盖 Gemini 4 与 3.8 系列模型），通过本地 Connect RPC (`RetrieveUserQuotaSummary` / `GetUserStatus`)、SQLite (`state.vscdb`) 以及原子缓存回退安全获取 `5h → 1w` 双窗口数据，无需外部 API 调用或凭据写入。

## 疑难排解

**出现 Claude 警告** — 打开下拉菜单查看具体原因。*Sign in to Claude Code again* 表示 OAuth 令牌已过期，请通过 Claude Code 的 CLI 或 IDE 扩展重新登录。**这不是 Claude 桌面应用**：登录 Claude.app 不会刷新此令牌。*Rate limited* 会自行解除；应用会退避等待 15 分钟并显示剩余时间。

**出现 Codex 警告** — 助手缺失或 Codex 尚未产生数据。重新运行安装程序，并使用一次 Codex CLI。

**出现 Gemini 警告** — Antigravity 尚未启动，或本地助手正在等待数据。请启动 Antigravity Desktop 或 Antigravity IDE。

**菜单栏与下拉菜单颜色不一致** — macOS 可能把半透明菜单栏视为浅色而菜单为深色。应用在深炭黑 `#20252B` 底色上进行原生 Retina 2x 绘制，无论浅色或深色壁纸都能保持清晰一致的专属配色。

## 卸载

```bash
curl -fsSL https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/uninstall.sh | bash
```

Windows（PowerShell）:

```powershell
irm https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/uninstall.ps1 | iex
```

## 许可证

[MIT](LICENSE) © 2026 Takayuki Miyano · Atlas Associates Inc.
