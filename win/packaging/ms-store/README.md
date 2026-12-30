# Microsoft Store (MSIX `runFullTrust`) & WinGet Submission Guide

## 1. Build Artifacts (Isolated `/tmp` Cross-Compile)

```bash
chmod +x win/bundle.sh
bash win/bundle.sh
```

This outputs four files under `win/dist/` and stamps checksums into `win/packaging/winget/AtlasAssociates.AIUsageBarometer.installer.yaml` and `win/packaging/ms-store/partner-center-submission.json`:

- `AIUsageBarometer-Setup-v<VERSION>.exe` (per-user silent NSIS installer, zero UAC)
- `AIUsageBarometer-Windows-x64-v<VERSION>.zip` (portable single `.exe`)
- `AIUsageBarometer-v<VERSION>.msix` (Microsoft Store `runFullTrust` MSIX package, quad version `1.<MINOR>.<PATCH>.0`)
- `SHA256SUMS-Windows-v<VERSION>.txt`

`win/bundle.sh` builds Microsoft's official `makemsix` (`microsoft/msix-packaging`) into `${TMPDIR:-/tmp}/aib-makemsix-cache/` on first run, packs `AppxManifest.xml` + `Assets/*.png` + static-CRT `AIUsageBarometer.exe`, and verifies the package round-trip with `makemsix unpack -ss` and byte-identical binary check.

### Optional Authenticode Signing for Standalone `.exe`

Set `AIB_WIN_SIGN_CMD` before calling `win/bundle.sh`:

```bash
AIB_WIN_SIGN_CMD="signtool sign /fd SHA256 /tr http://timestamp.digicert.com /td SHA256 /a" bash win/bundle.sh
```

## 2. Publish to `winget` (`microsoft/winget-pkgs`)

After uploading the `win/dist/` assets to GitHub Release `v<VERSION>`:

```powershell
winget validate --manifest win/packaging/winget
wingetcreate submit --prtitle "New version: AtlasAssociates.AIUsageBarometer version <VERSION>" win/packaging/winget
```

## 3. Submit to Microsoft Store (MSIX `runFullTrust` Packaged App)

Microsoft Store policy `10.2.9` requires commercial code signing for Unpackaged Win32 `.exe`/`.msi` submissions, whereas **MSIX** packages receive complimentary Microsoft Store code signing and hosting.

- **Store ID**: `9MW18M357CFL`
- **Identity Name**: `AtlasAssociatesInc.AIUsageBarometer`
- **Identity Publisher**: `CN=6112323D-9C43-4F32-82EE-083CF992892C`
- **Publisher Display Name**: `Atlas Associates Inc`
- **Package Family Name**: `AtlasAssociatesInc.AIUsageBarometer_n7a86xd6tnzqc`

When running inside the MSIX container (`GetCurrentPackageFamilyName` resolved dynamically from `kernel32.dll`), the app disables self-update checks/downloads (updates are managed by the Microsoft Store) and delegates `Open at login` to Windows Settings (`ms-settings:startupapps`) via `uap5:StartupTask`.

In Partner Center **Submission options**, document the `runFullTrust` justification: native Win32 System Tray (`Shell_NotifyIconW`), layered always-on-top Floating Bar (`UpdateLayeredWindow`), and read-only access to `%USERPROFILE%\.claude`, `%USERPROFILE%\.codex`, `%USERPROFILE%\.gemini`, and Windows Credential Manager (`CredReadW`).
