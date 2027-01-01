#!/usr/bin/env bash
# AI Usage Barometer — Isolated Windows x86_64 cross-build, NSIS installer & MSIX bundler
#
#   bash win/bundle.sh            → builds Setup .exe, portable .zip, .msix, SHA256SUMS into win/dist/
#   bash win/bundle.sh v0.11.2    → additionally uploads those 4 assets to the GitHub Release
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
command -v python3 >/dev/null || { echo "✘ python3 が見つかりません" >&2; exit 1; }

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

# ── Microsoft Store MSIX (runFullTrust) packaging in /tmp ──
MSIX_NAME="AIUsageBarometer-v${SHORT}.msix"
MSIX_PATH="$OUT/$MSIX_NAME"
rm -f "$MSIX_PATH"

IFS='.' read -r VER_MAJ VER_MIN VER_PAT _ <<< "$SHORT"
QUAD_VERSION="$((VER_MAJ + 1)).${VER_MIN}.${VER_PAT}.0"

MSIX_STAGE="$STAGE_DIR/msix_stage"
mkdir -p "$MSIX_STAGE/Assets"
cp "$EXE_PATH" "$MSIX_STAGE/AIUsageBarometer.exe"

echo "── MSIX ステージ生成 (v$SHORT → Quad $QUAD_VERSION) ──"
python3 - "$SHORT" "$QUAD_VERSION" "$MSIX_STAGE" "packaging/ms-store/AppxManifest.xml.in" "packaging/ms-store/partner-center-submission.json" <<'PY'
import json, math, pathlib, struct, sys, xml.sax.saxutils, zlib

ver, quad, stage_dir, tmpl_path, meta_path = sys.argv[1:6]
stage = pathlib.Path(stage_dir)
assets = stage / "Assets"
assets.mkdir(parents=True, exist_ok=True)

meta = json.loads(pathlib.Path(meta_path).read_text(encoding="utf-8"))
esc = xml.sax.saxutils.escape
tmpl = pathlib.Path(tmpl_path).read_text(encoding="utf-8")
manifest = (
    tmpl.replace("@IDENTITY_NAME@", esc(meta["identityName"]))
    .replace("@IDENTITY_PUBLISHER@", esc(meta["identityPublisher"]))
    .replace("@PUBLISHER_DISPLAY_NAME@", esc(meta["publisherDisplayName"]))
    .replace("@QUAD_VERSION@", esc(quad))
)
(stage / "AppxManifest.xml").write_text(manifest, encoding="utf-8")

BG = (0x20, 0x25, 0x2B)
BAR_BG = (0x33, 0x3A, 0x42)
BARS = [
    ((0xC6, 0x6D, 0x28), 0.88),  # Claude
    ((0x1A, 0x8B, 0xA6), 0.43),  # Codex
    ((0x15, 0x8F, 0x6A), 0.99),  # Gemini
]

def write_png(path: pathlib.Path, w: int, h: int, bg_fill: bool) -> None:
    side = min(w, h)
    ox = (w - side) * 0.5
    oy = (h - side) * 0.5
    tile_side = side * (0.86 if bg_fill else 1.0)
    tx = (w - tile_side) * 0.5
    ty = (h - tile_side) * 0.5
    r = tile_side * 0.22
    pad = tile_side * 0.14
    bar_h = tile_side * 0.11
    gap = (tile_side - pad * 2.0 - bar_h * 3.0) / 2.0
    span = tile_side - pad * 2.0
    # Slight visual framing for Wide tile
    frame_r = min(w, h) * 0.14
    raw = bytearray()
    for y in range(h):
        raw.append(0)  # filter type 0
        for x in range(w):
            lx = x + 0.5 - tx
            ly = y + 0.5 - ty
            if not bg_fill:
                cx = min(max(lx, r), tile_side - r)
                cy = min(max(ly, r), tile_side - r)
                dist = math.hypot(lx - cx, ly - cy)
                edge = r - dist + 0.5
                if edge <= 0.0:
                    raw.extend((0, 0, 0, 0))
                    continue
                alpha = int(round(min(max(edge, 0.0), 1.0) * 255.0))
                rgb = BG
            else:
                # Full opaque dark canvas so Wide tile blends cleanly on Start
                rgb = (0x16, 0x1A, 0x20)
                alpha = 255
                cx = min(max(lx, r), tile_side - r)
                cy = min(max(ly, r), tile_side - r)
                dist = math.hypot(lx - cx, ly - cy)
                if dist <= r + 0.5:
                    rgb = BG
            if 0.0 <= lx <= tile_side and 0.0 <= ly <= tile_side:
                for i, (colour, left) in enumerate(BARS):
                    top = pad + i * (bar_h + gap)
                    if top <= ly < top + bar_h and pad <= lx < tile_side - pad:
                        rgb = colour if lx < pad + span * left else BAR_BG
                        break
            raw.extend((rgb[0], rgb[1], rgb[2], alpha))

    def chunk(ctype: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(ctype + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + ctype + data + struct.pack(">I", crc)

    ihdr = struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b"")
    path.write_bytes(png)

specs = [
    ("Square44x44Logo.png", 44, 44, False),
    ("StoreLogo.png", 50, 50, False),
    ("SmallTile.png", 71, 71, False),
    ("Square150x150Logo.png", 150, 150, False),
    ("Wide310x150Logo.png", 310, 150, True),
    ("LargeTile.png", 310, 310, False),
]
for name, w, h, bg_fill in specs:
    write_png(assets / name, w, h, bg_fill)
PY

ensure_makemsix() {
  local cache="${TMPDIR:-/tmp}/aib-makemsix-cache"
  if [ -x "$cache/makemsix" ]; then
    echo "$cache"
    return 0
  fi
  command -v cmake >/dev/null || { echo "✘ cmake が見つかりません" >&2; exit 1; }
  command -v git >/dev/null || { echo "✘ git が見つかりません" >&2; exit 1; }
  echo "── Microsoft makemsix を /tmp でビルド中（初回のみ・キャッシュ保存） ──" >&2
  local src="$STAGE_DIR/msix-packaging"
  local bld="$STAGE_DIR/msix-build"
  git clone --depth 1 https://github.com/microsoft/msix-packaging.git "$src" >&2
  mkdir -p "$bld"
  cmake -S "$src" -B "$bld" \
    -DCMAKE_BUILD_TYPE=MinSizeRel \
    -DXML_PARSER=xerces \
    -DSKIP_BUNDLES=on \
    -DUSE_VALIDATION_PARSER=on \
    -DMSIX_PACK=on \
    -DMSIX_SAMPLES=off \
    -DMSIX_TESTS=off \
    -DUSE_MSIX_SDK_ZLIB=on \
    -DMACOS=on \
    -DCMAKE_OSX_ARCHITECTURES="$(uname -m)" \
    -DCMAKE_CXX_FLAGS="-Wno-error -Wno-deprecated-declarations" >&2
  cmake --build "$bld" --target makemsix --parallel "$(sysctl -n hw.ncpu 2>/dev/null || echo 4)" >&2

  mkdir -p "$cache"
  local bin
  bin="$(find "$bld" -type f -name makemsix -perm -111 | head -n 1)"
  [ -n "$bin" ] || { echo "✘ makemsix バイナリのビルドに失敗しました" >&2; exit 1; }
  cp "$bin" "$cache/makemsix"
  chmod +x "$cache/makemsix"
  find "$bld" -type f -name "*.dylib" -exec cp {} "$cache/" \;
  echo "$cache"
}

MAKEMSIX_DIR="$(ensure_makemsix)"
echo "── MSIX パック & スキーマ / ブロックマップ検証 ──"
DYLD_LIBRARY_PATH="$MAKEMSIX_DIR" "$MAKEMSIX_DIR/makemsix" pack -d "$MSIX_STAGE" -p "$MSIX_PATH"

MSIX_VERIFY="$STAGE_DIR/msix_verify"
mkdir -p "$MSIX_VERIFY"
DYLD_LIBRARY_PATH="$MAKEMSIX_DIR" "$MAKEMSIX_DIR/makemsix" unpack -p "$MSIX_PATH" -d "$MSIX_VERIFY" -ss
cmp -s "$EXE_PATH" "$MSIX_VERIFY/AIUsageBarometer.exe" || {
  echo "✘ MSIX 展開後の AIUsageBarometer.exe が元バイナリと一致しません" >&2
  exit 1
}
echo "✔ MSIX スキーマ・AppxBlockMap・バイナリ完全一致検証通過 ($MSIX_NAME)"

SUMS_NAME="SHA256SUMS-Windows-v${SHORT}.txt"
SUMS_PATH="$OUT/$SUMS_NAME"
SETUP_SHA="$(shasum -a 256 "$SETUP_PATH" | awk '{print toupper($1)}')"
ZIP_SHA="$(shasum -a 256 "$ZIP_PATH" | awk '{print toupper($1)}')"
MSIX_SHA="$(shasum -a 256 "$MSIX_PATH" | awk '{print toupper($1)}')"
printf '%s  %s\n%s  %s\n%s  %s\n' \
  "$(printf '%s' "$SETUP_SHA" | tr '[:upper:]' '[:lower:]')" "$SETUP_NAME" \
  "$(printf '%s' "$ZIP_SHA" | tr '[:upper:]' '[:lower:]')" "$ZIP_NAME" \
  "$(printf '%s' "$MSIX_SHA" | tr '[:upper:]' '[:lower:]')" "$MSIX_NAME" \
  > "$SUMS_PATH"

# Stamp version, URLs, and SHA-256 checksums into winget & MS Store manifests.
python3 - "$SHORT" "$QUAD_VERSION" "$SETUP_SHA" "$MSIX_SHA" "$SETUP_NAME" <<'PY'
import json, pathlib, re, sys

ver, quad, sha_upper, msix_sha_upper, setup_name = sys.argv[1:6]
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
        txt = re.sub(r'^ReleaseNotesUrl: .*$', f'ReleaseNotesUrl: https://github.com/taka-avantgarde/ai-usage-barometer/releases/tag/v{ver}', txt, flags=re.M)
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
    data["msixQuadVersion"] = quad
    data["msixSha256"] = msix_sha_upper
    data["installerUrl"] = url
    data["installerSha256"] = sha_upper
    ms.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
PY

echo "✔ $SETUP_PATH ($(du -h "$SETUP_PATH" | cut -f1))"
echo "✔ $ZIP_PATH ($(du -h "$ZIP_PATH" | cut -f1))"
echo "✔ $MSIX_PATH ($(du -h "$MSIX_PATH" | cut -f1))"
echo "✔ $SUMS_PATH"

if [ -n "$RELEASE_TAG" ]; then
  echo "── Release ($RELEASE_TAG) に添付 ──"
  gh release upload "$RELEASE_TAG" "$SETUP_PATH" "$ZIP_PATH" "$MSIX_PATH" "$SUMS_PATH" --clobber
  echo "✔ $RELEASE_TAG に Windows 資産（EXE / ZIP / MSIX / SHA256SUMS）を添付しました"
fi
