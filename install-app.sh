#!/bin/bash
# AI Usage Barometer — アプリ版を入れる。Xcode は要らない。
#
#   /bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/install-app.sh)"
#
# 何度実行しても安全。設定 (~/.cache/claude-codex-bar/) はそのまま残る。
set -e
export PATH="/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin"
O=taka-avantgarde
R=ai-usage-barometer
NAME="AI Usage Barometer"
DEST="/Applications/$NAME.app"

command -v curl >/dev/null || { echo "✘ curl がありません"; exit 1; }

echo "── 最新版を探しています ──"
API="https://api.github.com/repos/$O/$R/releases/latest"
URL=$(curl -fsSL --connect-timeout 5 --max-time 15 "$API" | grep -o 'https://[^"]*AIUsageBarometer-v[^"]*\.zip' | head -1)
if [ -z "$URL" ]; then
  echo "✘ 配布用の .app がまだ公開されていません。"
  echo "  ソースから動かす場合:"
  echo "    git clone https://github.com/$O/$R.git"
  echo "    cd $R/app && swift run"
  exit 1
fi
echo "  $URL"

T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
curl -fsSL --connect-timeout 5 --max-time 30 "$URL" -o "$T/app.zip"
ditto -x -k "$T/app.zip" "$T/x"
SRC=$(find "$T/x" -maxdepth 1 -name '*.app' -print -quit)
[ -n "$SRC" ] || { echo "✘ zip の中に .app がありません"; exit 1; }

# アプリ自身の自動更新から呼ばれた場合、先に kill すると launchd が子プロセスごと終了させ
# rm -rf の直後に中断して .app が消えるため、ステージング完了・差し替え後に再起動する。
STAGE="$DEST.new.$$"
rm -rf "$STAGE"
ditto "$SRC" "$STAGE"

# Fail-closed: Developer ID 署名・Apple 公証・TeamIdentifier が一致しないバンドルは絶対に配置しない。
# claude-codex.60s.sh --update の最小 PATH 下でも動作するよう絶対パスで呼び出す。
CODESIGN="/usr/bin/codesign"
SPCTL="/usr/sbin/spctl"
TEAM_ID="$("$CODESIGN" -dv "$STAGE" 2>&1 | sed -n 's/^TeamIdentifier=//p' | head -1)"
if ! "$CODESIGN" --verify --strict "$STAGE" >/dev/null 2>&1 || \
   ! "$SPCTL" --assess --type execute "$STAGE" >/dev/null 2>&1 || \
   [ "$TEAM_ID" != "NCPKFUCRCS" ]; then
  echo "✘ 署名または Apple 公証の検証に失敗しました (TeamIdentifier=${TEAM_ID:-none})" >&2
  rm -rf "$STAGE"
  exit 1
fi
echo "  （署名・Apple 公証・Team ID 検証済み）"

rm -rf "$DEST"
mv "$STAGE" "$DEST"
[ "$DEST" = "/Applications/$NAME.app" ] && rm -rf "$HOME/Applications/$NAME.app" 2>/dev/null || true
rm -f "$HOME/SwiftBar/claude-codex.60s.sh" "$HOME/SwiftBar/ai-usage.60s.sh" "$HOME/SwiftBar/claude-usage.60s.sh" 2>/dev/null || true
rm -rf "$HOME/SwiftBar/.ai-usage-barometer" 2>/dev/null || true
rm -f "$HOME/.cache/claude-codex-bar/latest_release" 2>/dev/null || true
# Clear stale Gemini/Codex caches so the upgraded app immediately fetches live 5h & 1w data
rm -f "$HOME/.cache/gemini-usage-barometer/usage.json" "$HOME/.cache/codex-usage-barometer/usage.json" 2>/dev/null || true

echo "✔ $DEST"
RAW_VER="$(defaults read "$DEST/Contents/Info" CFBundleShortVersionString 2>/dev/null || echo "")"
RAW_VER="${RAW_VER#v}"
if ! [[ "$RAW_VER" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "✘ 不正なバージョン文字列です: ${RAW_VER:-empty}" >&2
  exit 1
fi
mkdir -p "$HOME/.cache/claude-codex-bar" 2>/dev/null || true
chmod 700 "$HOME/.cache/claude-codex-bar" 2>/dev/null || true
chmod 600 "$HOME/.cache/claude-codex-bar"/* 2>/dev/null || true
TMP_VER="$HOME/.cache/claude-codex-bar/auto_updated_version.tmp.$$"
if printf 'v%s\n' "$RAW_VER" > "$TMP_VER" 2>/dev/null; then
  chmod 600 "$TMP_VER" 2>/dev/null || true
  mv -f "$TMP_VER" "$HOME/.cache/claude-codex-bar/auto_updated_version" 2>/dev/null || rm -f "$TMP_VER" 2>/dev/null || true
fi
( osascript -e "display notification \"Updated to v${RAW_VER} — Claude, Codex & Gemini (5h & 1w) native app ready.\" with title \"AI Usage Barometer\"" 2>/dev/null || true ) >/dev/null 2>&1 &
nohup /bin/sh -c '
  sleep 0.4
  /usr/bin/killall AIUsageBarometer 2>/dev/null || true
  for _ in 1 2 3 4 5 6 7 8 9 10; do
    /usr/bin/pgrep -x AIUsageBarometer >/dev/null 2>&1 || break
    sleep 0.2
  done
  /usr/bin/pgrep -x AIUsageBarometer >/dev/null 2>&1 && /usr/bin/killall -9 AIUsageBarometer 2>/dev/null || true
  sleep 0.2
  /usr/bin/open "/Applications/AI Usage Barometer.app"
' >/dev/null 2>&1 </dev/null &
echo
echo "右クリックで設定（表示するサービス／％／置き場所）。"
echo "置き場所は メニューバー・Dockアイコン・フローティングバー から選べます。"
