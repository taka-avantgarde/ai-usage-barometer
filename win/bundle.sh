#!/usr/bin/env bash
# AI Usage Barometer — Isolated Windows x86_64 cross-build & NSIS installer bundler
#
#   bash win/bundle.sh            → builds Setup .exe, portable .zip, SHA256SUMS into win/dist/
#   bash win/bundle.sh v0.11.0    → additionally uploads those 3 assets to the GitHub Release
#
set -euo pipefail

cd "$(dirname "$0")"
ROOT="$(cd .. && pwd)"
RELEASE_TAG="${1:-}"

SHORT="$(grep -m1 '^VERSION=' "$ROOT/claude-codex.60s.sh" | sed 's/.*"v*\(.*\)"/\1/')"
CARGO_VER="$(grep -m1 '^version = ' Cargo.toml | sed 's/.*"\(.*\)"/\1/')"
if [ "$SHORT" != "$CARGO_VER" ]; then
  echo "✘ バージョン不一致: claude-codex.60s.sh ($SHORT) != win/Cargo.toml ($CARGO_VER)" >&2
  exit 1
fi

export PATH="/opt/homebrew/opt/llvm/bin:/opt/homebrew/bin:$HOME/.cargo/bin:$PATH"
command -v cargo-xwin >/dev/null || { echo "✘ cargo-xwin が見つかりません" >&2; exit 1; }
command -v makensis >/dev/null || { echo "✘ makensis が見つかりません" >&2; exit 1; }

STAGE_DIR="$(mktemp -d "${TMPDIR:-/tmp}/ai-usage-barometer-win-build.XXXXXX")"
trap 'rm -rf "$STAGE_DIR"' EXIT

export CARGO_TARGET_DIR="$STAGE_DIR/target"
OUT="$PWD/dist"
mkdir -p "$OUT"

echo "── Windows x86_64 リリースビルド (v$SHORT, /tmp 隔離, +crt-static) ──"
export RUSTFLAGS="${RUSTFLAGS:-} -C target-feature=+crt-static"
cargo xwin build --release --target x86_64-pc-windows-msvc

EXE_PATH="$CARGO_TARGET_DIR/x86_64-pc-windows-msvc/release/AIUsageBarometer.exe"
[ -f "$EXE_PATH" ] || { echo "✘ AIUsageBarometer.exe が見つかりません: $EXE_PATH" >&2; exit 1; }

# Fail-closed PE import gate: forbid dynamic VC++ CRT or eager winsqlite3.dll imports
LLVM_READOBJ="/opt/homebrew/opt/llvm/bin/llvm-readobj"
if [ -x "$LLVM_READOBJ" ]; then
  if "$LLVM_READOBJ" --coff-imports "$EXE_PATH" | grep -Eqi 'Name:.*(VCRUNTIME|api-ms-win-crt|winsqlite3\.dll)'; then
    echo "✘ 不正な動的依存 DLL が検出されました:" >&2
    "$LLVM_READOBJ" --coff-imports "$EXE_PATH" | grep -i 'Name:' >&2
    exit 1
  fi
  echo "✔ PE 静的 CRT 検証通過（VCRUNTIME / api-ms-win-crt / winsqlite3 静的依存ゼロ）"
fi

ICO_PATH="$(find "$CARGO_TARGET_DIR/x86_64-pc-windows-msvc/release/build" -name app.ico -print -quit)"
[ -f "$ICO_PATH" ] || { echo "✘ app.ico が見つかりません" >&2; exit 1; }

if [ -n "${AIB_WIN_SIGN_CMD:-}" ]; then
  echo "── Authenticode 署名 (EXE) ──"
  $AIB_WIN_SIGN_CMD "$EXE_PATH"
fi

SETUP_NAME="AIUsageBarometer-Setup-v${SHORT}.exe"
SETUP_PATH="$OUT/$SETUP_NAME"
rm -f "$SETUP_PATH"

echo "── NSIS インストーラ生成 ──"
makensis -V2 \
  -DVERSION="$SHORT" \
  -DBIN_PATH="$EXE_PATH" \
  -DICON_PATH="$ICO_PATH" \
  -DOUT_PATH="$SETUP_PATH" \
  installer.nsi

if [ -n "${AIB_WIN_SIGN_CMD:-}" ]; then
  echo "── Authenticode 署名 (Setup EXE) ──"
  $AIB_WIN_SIGN_CMD "$SETUP_PATH"
fi

ZIP_NAME="AIUsageBarometer-Windows-x64-v${SHORT}.zip"
ZIP_PATH="$OUT/$ZIP_NAME"
rm -f "$ZIP_PATH"
PORTABLE_DIR="$STAGE_DIR/portable"
mkdir -p "$PORTABLE_DIR"
cp "$EXE_PATH" "$PORTABLE_DIR/AIUsageBarometer.exe"
(cd "$PORTABLE_DIR" && zip -q -9 "$ZIP_PATH" AIUsageBarometer.exe)

SUMS_NAME="SHA256SUMS-Windows-v${SHORT}.txt"
SUMS_PATH="$OUT/$SUMS_NAME"
SETUP_SHA="$(shasum -a 256 "$SETUP_PATH" | awk '{print toupper($1)}')"
ZIP_SHA="$(shasum -a 256 "$ZIP_PATH" | awk '{print toupper($1)}')"
printf '%s  %s\n%s  %s\n' \
  "$(printf '%s' "$SETUP_SHA" | tr '[:upper:]' '[:lower:]')" "$SETUP_NAME" \
  "$(printf '%s' "$ZIP_SHA" | tr '[:upper:]' '[:lower:]')" "$ZIP_NAME" \
  > "$SUMS_PATH"

# Stamp version, URL, and SHA-256 into winget & MS Store manifests.
python3 - "$SHORT" "$SETUP_SHA" "$SETUP_NAME" <<'PY'
import json, pathlib, re, sys

ver, sha_upper, setup_name = sys.argv[1], sys.argv[2], sys.argv[3]
url = f"https://github.com/taka-avantgarde/ai-usage-barometer/releases/download/v{ver}/{setup_name}"

for path_str in [
    "packaging/winget/AtlasAssociates.AIUsageBarometer.yaml",
    "packaging/winget/AtlasAssociates.AIUsageBarometer.locale.en-US.yaml",
    "packaging/winget/AtlasAssociates.AIUsageBarometer.locale.ja-JP.yaml",
]:
    p = pathlib.Path(path_str)
    if p.exists():
        txt = p.read_text(encoding="utf-8")
        txt = re.sub(r'^PackageVersion: .*$', f'PackageVersion: {ver}', txt, flags=re.M)
        p.write_text(txt, encoding="utf-8")

inst = pathlib.Path("packaging/winget/AtlasAssociates.AIUsageBarometer.installer.yaml")
if inst.exists():
    txt = inst.read_text(encoding="utf-8")
    txt = re.sub(r'^PackageVersion: .*$', f'PackageVersion: {ver}', txt, flags=re.M)
    txt = re.sub(r'InstallerUrl: .*$', f'InstallerUrl: {url}', txt, flags=re.M)
    txt = re.sub(r'InstallerSha256: .*$', f'InstallerSha256: {sha_upper}', txt, flags=re.M)
    inst.write_text(txt, encoding="utf-8")

ms = pathlib.Path("packaging/ms-store/partner-center-submission.json")
if ms.exists():
    data = json.loads(ms.read_text(encoding="utf-8"))
    data["version"] = ver
    data["installerUrl"] = url
    data["installerSha256"] = sha_upper
    ms.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
PY

echo "✔ $SETUP_PATH ($(du -h "$SETUP_PATH" | cut -f1))"
echo "✔ $ZIP_PATH ($(du -h "$ZIP_PATH" | cut -f1))"
echo "✔ $SUMS_PATH"

if [ -n "$RELEASE_TAG" ]; then
  echo "── Release ($RELEASE_TAG) に添付 ──"
  gh release upload "$RELEASE_TAG" "$SETUP_PATH" "$ZIP_PATH" "$SUMS_PATH" --clobber
  echo "✔ $RELEASE_TAG に Windows 資産を添付しました"
fi
