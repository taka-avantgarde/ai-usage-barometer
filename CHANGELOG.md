# Changelog

## 0.11.2 — 2026-12-31

- Switch Microsoft Store distribution from Unpackaged Win32 (rejected under policy `10.2.9` for unsigned `.exe`) to **MSIX (`runFullTrust`)** (`Store ID: 9MW18M357CFL`, `AtlasAssociatesInc.AIUsageBarometer`), enabling complimentary Microsoft Store code signing and hosting.
- Add zero-new-import runtime MSIX detection (`GetCurrentPackageFamilyName` via dynamic `GetProcAddress` in `win/src/providers/updater.rs`) that disables self-update checks/downloads under Microsoft Store management (Policy `10.2.4`) and delegates startup registration to `uap5:StartupTask` (`ms-settings:startupapps`) in `win/src/win32_ui.rs`.
- Extend `win/bundle.sh` to build and fail-closed validate `AIUsageBarometer-v<VERSION>.msix` (quad version `1.11.2.0`) directly on macOS in isolated `/tmp` using Microsoft's `makemsix` (`msix-packaging`), including pure-Python anti-aliased tile/logo PNG generation and round-trip unpack verification.
- Keep standalone NSIS `.exe`, portable `.zip`, `install.ps1`, and `winget` (`AtlasAssociates.AIUsageBarometer`) unchanged for direct GitHub Releases.

## 0.11.1 — 2026-12-28

- Statically link the Windows MSVC CRT (`-C target-feature=+crt-static` via `win/.cargo/config.toml` and `win/bundle.sh`) so `AIUsageBarometer.exe` runs on clean Windows 10/11 machines and Windows Sandbox with zero `VCRUNTIME140.dll` or `api-ms-win-crt-*.dll` dependencies.
- Load `winsqlite3.dll` lazily at runtime with `LOAD_LIBRARY_SEARCH_SYSTEM32` (`win/src/providers/gemini.rs`) to remove it from the static PE import table and prevent DLL-hijacking risks.
- Add a fail-closed `llvm-readobj --coff-imports` gate to `win/bundle.sh` and derive the WinHTTP User-Agent version dynamically from `CARGO_PKG_VERSION`.

## 0.11.0 — 2026-12-26

- Add native Windows app (`win/`): zero-dependency Rust + Win32 GUI binary (`AIUsageBarometer.exe`) supporting Claude, Codex, and Gemini (`5h → 1w`) via WinHTTP, Windows Credential Manager (`CredReadW`), `winsqlite3.dll`, and optional WSL home fallback.
- Implement all 3 independent Windows surfaces matching macOS: **System tray** (`Shell_NotifyIconW` live multi-bar icon + balloon alerts), **Taskbar icon** (`WM_SETICON` live tile), and **Floating bar** (`UpdateLayeredWindow` anti-aliased BGRA, edge snap, monitor clamping, fullscreen auto-hide, hover recovery tooltips), plus dark **Settings**, **Detail**, and **First run** windows.
- Add isolated `/tmp` Windows cross-build script (`win/bundle.sh`), per-user silent NSIS installer (`win/installer.nsi`), PowerShell `install.ps1` / `uninstall.ps1` with fail-closed SHA-256 verification, `winget` v1.9.0 manifests (`win/packaging/winget/`), and Microsoft Store Unpackaged Win32 submission kit (`win/packaging/ms-store/`).
- Add Windows PowerShell one-line install/uninstall snippets to all 14 `README*.md` files and integrate `cargo test`, `cargo xwin check`, and Windows version/SwiftBar parity checks into `scripts/verify-release.sh`.

## 0.10.7 — 2026-12-25

- Roll out universal auto-update recovery (`v0.10.7`) to unblock all existing `v0.7.x`–`v0.10.6` users, including cohorts that cached `auto_updated_version = v0.10.6` before commit `be8a2de` fixed `/usr/sbin/spctl` under minimal `PATH`.
- Replace fixed relaunch delay in `install-app.sh` with a deterministic PID-exit handshake (`/usr/bin/killall`, `/usr/bin/pgrep`, `/usr/bin/open`) and remove any shadowing `$HOME/Applications/AI Usage Barometer.app` duplicate on upgrade.
- Switch `AppDelegate` update deduplication to in-memory `attemptedUpdateVersion` (preventing stale on-disk markers from permanently stalling older running bundles) and trigger immediate refresh & update checks on macOS wake (`NSWorkspace.didWakeNotification`).
- Scope `.github/workflows/verify.yml` `push` trigger to `main` (preserving unrestricted `pull_request`) to eliminate competing tag/main macOS arm64 runner contention.

## 0.10.6 — 2026-12-25

- Enforce fail-closed Developer ID signature, Apple notarization (`spctl`), and `TeamIdentifier=NCPKFUCRCS` verification in `install-app.sh`, removing the legacy unsigned quarantine-removal fallback.
- Enforce strict SemVer validation (`^v?[0-9]+\.[0-9]+\.[0-9]+$`) on release tags and `CFBundleShortVersionString` before storing update state or invoking `osascript` notifications.
- Add pure-Bash direct JSON fast-path in `claude-codex.60s.sh --json` calling `gemini-usage.sh --json` (skipping the second Python formatting pass while retaining text fallback for mock fixtures), cache `Settings` in memory behind `NSLock` (`0` main-thread syscalls on menu popup), and add hover recovery tooltips on floating/compact gauge surfaces.
- Consolidate duplicate GitHub Actions workflows into `verify.yml` covering all pushes and PRs, add SwiftPM `XCTest` unit tests (`AIUsageBarometerTests`), and sync `DESIGN.md`.

## 0.10.5 — 2026-12-18

- Speed up `claude-codex.60s.sh --json` by 8.6x (`1,299 ms → 150 ms`) by replacing ~120 per-refresh subshells, `sed`, and `awk` forks with Bash 3.2 native regex (`BASH_REMATCH`), `printf -v` zero-fork JSON serialization, integer fast-paths, and single-pass `jq` extraction in `codex-usage.sh`.
- Enforce strict `0600` (`umask 077` + Swift `.posixPermissions: 0o600`) across all files in `~/.cache/claude-codex-bar/`.
- Neutralize CRLF (`\r`) and quote edge cases in helper output / JSON serialization, and add a strict `Content-Security-Policy` (`default-src 'none'`) to `settings.html`.

## 0.10.4 — 2026-12-09

- Eliminate `ps -ax` credential exposure across Claude, Codex, and Gemini by passing auth headers and refresh tokens via stdin (`curl -K -` / `--data-binary @-`) and moving Antigravity local Connect RPC to in-process Python `urllib.request` (eliminating 2 external `curl` forks per poll and bypassing `HTTP_PROXY`).
- Move auto-update logs out of shared `/tmp` into user-private `chmod 700` `~/.cache/claude-codex-bar/update.log`.
- Modernize GitHub Actions CI (`macos-latest`, immutable `actions/checkout` v7.0.1 commit SHA pin, least-privilege `permissions: contents: read`, and job timeouts) and remove superseded v0.1–v0.2 scratch release-note files.

## 0.10.3 — 2026-11-25

- Ship Apple-notarized Universal Binary (`arm64` + `x86_64`) for Apple Silicon and Intel Macs.
- Harden background auto-update (`--update` / `install-app.sh`) with dedicated timeouts, stale Gemini/Codex cache purge on upgrade, atomic `auto_updated_version` tracking, and detached relaunch.
- Add Antigravity 2.x live daemon quota discovery (`~/.gemini/antigravity/daemon/*.json`) for `5h → 1w`, `--force` instant cache bypass on **Refresh now** / **Save**, and full 14-language README parity.

## 0.2.7 — 2026-07-30

- Restore the stable unified menu-bar UI after the Claude status-line experiments.
- Bundle a tested Codex helper in this repository instead of downloading a moving external copy.
- Remove the Bash 4-only `;;&` branch syntax so the helper works with macOS system Bash 3.2.
- Rebuild the exact-colour vector header after every upgrade to prevent stale or corrupted colours.
- Keep Claude and Codex independent: unavailable data from one provider no longer hides the other provider.
- Preserve independent colour stages for every 5h/7d window.
- Update all 14 READMEs, installer tests, and release notes.

## 0.2.1 — 2026-07-29

- Replace the undocumented Claude OAuth usage request and the v0.2.0 `Warming up` guess with Claude Code’s documented `statusLine.rate_limits` payload.
- Capture `five_hour` and `seven_day` independently after Claude Code’s first API response in a session.
- Preserve and chain any existing Claude Code status line, and restore it during uninstall.
- Stop reading Claude OAuth tokens, macOS Keychain entries, and `~/.claude/.credentials.json`.
- Keep the last valid official snapshot when a pre-response status-line event has no `rate_limits` field.
- Roll a captured window to 0% used locally after its documented reset time passes.
- Keep Codex’s 300-minute window detection dynamic so the 5h bar appears automatically when returned.
- Update all 14 READMEs and add migration, privacy, installer, and restoration tests.

## 0.2.0 — 2026-07-29

- Recover automatically when the Claude helper reports `Warming up` after a quota reset.
- Treat successful Claude responses with null 5h/7d windows as an idle/reset state and restore both gauges at 100% left.
- Retry Claude usage directly from the local Claude Code OAuth session without putting the token in the process command line or plugin cache.
- Roll stale pre-reset Claude snapshots to 0% used once their reset timestamp has passed.
- Keep Codex windows fully dynamic: a returned 300-minute window automatically adds the 5h gauge on the next refresh.
- Add regression tests for Claude reset/zero/null states and Codex weekly-only → 5h+7d transitions.

## 0.1.9 — 2026-07-29

- Replace the Swift-compiled PNG renderer with a tiny vector PDF generated by the plugin itself.
- Remove the Xcode Command Line Tools requirement.
- Preserve the exact requested HEX colour for every Claude and Codex window independently.
- Draw menu-bar labels, solid remaining-capacity cells, and checkerboard used-capacity cells as vector graphics.
- Keep the plain-text fallback if SwiftBar cannot load the generated image.

## 0.1.8 — 2026-07-29

- Replace the macOS menu-bar header’s unsupported 24-bit ANSI sequences with a transparent PNG renderer.
- Preserve the exact requested HEX colour for every Claude and Codex window independently.
- Fix the black gauges and bright-green separator shown by SwiftBar when it parsed RGB bytes as legacy ANSI attributes.
- Cache the native renderer and generated header image so normal refreshes stay fast.

## 0.1.7 — 2026-07-29

- Apply the requested three-stage palette directly to the macOS menu-bar header.
- Evaluate Claude 5h and 7d independently, so 99% left and 3% left cannot share a colour.
- Install the local SwiftBar plugin before publishing to GitHub, so the visible bar updates immediately.
- Claude: `#b54f02`, `#B85A00`, `#ff7045`; Codex: `#4F7FA8`, `#0e8ba1`, `#ed5d40`.

## 0.1.6 — 2026-07-29

- Force Claude 5h and 7d to calculate their colour independently from each window’s own percentage.
- Add a per-window gauge fallback when a helper does not include a numeric percentage.
- Keep the requested palettes exactly: Claude `#b54f02`, `#B85A00`, `#ff7045`; Codex `#4F7FA8`, `#0e8ba1`, `#ed5d40`.
- Restart SwiftBar during the update so an older cached plugin cannot remain visible.

## 0.1.5 — 2026-07-29

- Colour each 5h/7d window independently instead of applying one provider-wide colour.
- Claude palette: `#b54f02`, `#B85A00`, `#ff7045`.
- Codex palette: `#4F7FA8`, `#0e8ba1`, `#ed5d40`.
- Thresholds remain 0–69%, 70–89%, and 90–100% used.
- Use exact 24-bit RGB ANSI colours in the macOS menu bar and matching colours in the dropdown.

## 0.1.4 — 2026-07-29

- Keep Claude unmistakably orange while reducing only its brightness.
- Claude now uses dark saturated orange (ANSI 166 / `#B85A00`) instead of brown-leaning amber.
- Codex remains unchanged at muted steel blue (ANSI 67 / `#4F7FA8`).

## 0.1.3 — 2026-07-29

- Darken only the Claude segment for a quieter menu-bar appearance.
- Claude now uses deep burnt amber (ANSI 130 / `#8F4F1F`).
- Codex remains unchanged at muted steel blue (ANSI 67 / `#4F7FA8`).

## 0.1.2 — 2026-07-29

- Tone down the macOS menu-bar palette for a calmer appearance.
- Claude now uses muted amber (ANSI 172 / `#B86F27`).
- Codex now uses muted steel blue (ANSI 67 / `#4F7FA8`).
- The separator is slightly dimmer (ANSI 242).

## 0.1.1 — 2026-07-29

- Force colour rendering in the macOS menu bar with SwiftBar ANSI mode.
- Claude uses ANSI 256-colour orange (208); Codex uses blue (39).
- Explicitly disable symbol parsing in the header to avoid conflicts with ANSI styling.

## 0.1.0 — 2026-07-29

- First unified Claude + Codex release.
- One multi-colour menu-bar item: Claude orange, Codex blue.
- Service names removed from the macOS menu bar.
- Per-service visibility toggles under Settings.
- One-line installer for Macs with or without Homebrew.
