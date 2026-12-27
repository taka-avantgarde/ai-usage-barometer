# Microsoft Store (Unpackaged Win32) & WinGet Submission Guide

## 1. Build Artifacts (Isolated `/tmp` Cross-Compile)

```bash
chmod +x win/bundle.sh
bash win/bundle.sh
```

This outputs three files under `win/dist/` and stamps the SHA-256 checksum into both `win/packaging/winget/AtlasAssociates.AIUsageBarometer.installer.yaml` and `win/packaging/ms-store/partner-center-submission.json`:

- `AIUsageBarometer-Setup-v0.11.0.exe` (per-user silent NSIS installer, zero UAC)
- `AIUsageBarometer-Windows-x64-v0.11.0.zip` (portable single `.exe`)
- `SHA256SUMS-Windows-v0.11.0.txt`

### Optional Authenticode Signing (Azure Trusted Signing / signtool)

Set `AIB_WIN_SIGN_CMD` before calling `win/bundle.sh`:

```bash
AIB_WIN_SIGN_CMD="signtool sign /fd SHA256 /tr http://timestamp.digicert.com /td SHA256 /a" bash win/bundle.sh
```

## 2. Publish to `winget` (`microsoft/winget-pkgs`)

After uploading the 3 `win/dist/` files to GitHub Release `v0.11.0`:

```powershell
winget validate --manifest win/packaging/winget
wingetcreate submit --prtitle "New version: AtlasAssociates.AIUsageBarometer version 0.11.0" win/packaging/winget
```

## 3. Submit to Microsoft Store (Unpackaged Win32 Desktop App)

Unlike the Mac App Store, Microsoft Store allows **Unpackaged Win32** installers without App Sandbox, so `AIUsageBarometer.exe` keeps full read access to:

- Windows Credential Manager (`Claude Code-credentials`) and `%USERPROFILE%\.claude\.credentials.json`
- `%USERPROFILE%\.codex\auth.json` and `sessions\rollout-*.jsonl`
- `%USERPROFILE%\.gemini\antigravity\daemon\*.json` (`127.0.0.1` Connect RPC) and `%APPDATA%\Antigravity\...\state.vscdb`

Submission steps in Microsoft Partner Center:

1. Create a new **MSI or EXE app** (Unpackaged Win32) named **AI Usage Barometer**.
2. Enter the values from `partner-center-submission.json`:
   - **Package URL**: `installerUrl`
   - **Architecture**: `x64`
   - **Installer parameters (silent)**: `/S`
   - **Installer return codes**: `0` (success)
3. Set category to **Developer tools**, attach the license (`MIT`), and reference `https://github.com/taka-avantgarde/ai-usage-barometer#data-sources` as the privacy policy.
4. Submit for certification (typically 1–3 business days).
