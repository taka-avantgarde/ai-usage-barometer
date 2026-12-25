#!/usr/bin/env bash
set -euo pipefail
trap 'echo "✘ tests/run.sh failed at line $LINENO: $BASH_COMMAND" >&2' ERR
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TMP_ROOT="${TMPDIR:-/tmp}"
[[ -d "$TMP_ROOT" && -w "$TMP_ROOT" ]] || TMP_ROOT="/tmp"
TMP="$(mktemp -d "${TMP_ROOT%/}/ai-usage-tests.XXXXXX" 2>/dev/null || mktemp -d "/tmp/ai-usage-tests.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT
mkdir -p "$TMP/support" "$TMP/cache" "$TMP/home/.claude"

assert_spec_line() {
  local spec="$1" colour="$2" text="$3"
  grep -Fqx "$(printf '%s\t%s' "$colour" "$text")" "$spec"
}

run_plugin() {
  local cache="$1" claude_cache="$2"
  mkdir -p "$cache"
  AI_USAGE_SUPPORT_DIR="$TMP/support" \
  AI_USAGE_CACHE_DIR="$cache" \
  AI_USAGE_CLAUDE_STATUS_CACHE="$claude_cache" \
  AI_USAGE_HEADER_IMAGE_B64="VEVTVA==" \
  AI_USAGE_HEADER_SPEC_DUMP="$cache/header-spec.tsv" \
  SWIFTBAR_PLUGIN_PATH="$ROOT/ai-usage.60s.sh" \
  "$ROOT/ai-usage.60s.sh"
}

for script in \
  ai-usage.60s.sh claude-codex.60s.sh install.sh uninstall.sh claude-usage.sh codex-usage.sh gemini-usage.sh \
  claude-statusline-capture.sh configure-claude-statusline.sh update.sh tests/colours.sh tests/run.sh; do
  bash -n "$ROOT/$script"
done
grep -q 'swiftbar://refreshplugin?name=claude-codex.60s.sh' "$ROOT/settings.html"

"$ROOT/tests/colours.sh"

# Official Claude Code statusLine capture, including transparent chaining of an
# existing user status line.
cat > "$TMP/original-statusline.sh" <<'ORIGINAL'
#!/usr/bin/env bash
input="$(cat)"
printf 'ORIGINAL:%s\n' "$(printf '%s' "$input" | jq -r '.model.display_name')"
ORIGINAL
chmod +x "$TMP/original-statusline.sh"
cat > "$TMP/home/.claude/ai-usage-barometer-statusline-backup.json" <<JSON
{"type":"command","command":"$TMP/original-statusline.sh","padding":2}
JSON
NOW="$(date +%s)"
RESET_5=$((NOW + 7200))
RESET_7=$((NOW + 259200))
cat > "$TMP/statusline-input.json" <<JSON
{
  "session_id":"session-test",
  "version":"2.1.90",
  "model":{"display_name":"Opus"},
  "rate_limits":{
    "five_hour":{"used_percentage":1,"resets_at":$RESET_5},
    "seven_day":{"used_percentage":97,"resets_at":$RESET_7}
  }
}
JSON
CAPTURE_CACHE="$TMP/cache/claude-statusline.json"
CAPTURE_OUT="$(HOME="$TMP/home" AI_USAGE_CACHE_DIR="$TMP/cache" AI_USAGE_CLAUDE_STATUS_CACHE="$CAPTURE_CACHE" AI_USAGE_CLAUDE_STATUSLINE_PATH="$TMP/home/.claude/ai-usage-barometer-statusline.sh" "$ROOT/claude-statusline-capture.sh" < "$TMP/statusline-input.json")"
[[ "$CAPTURE_OUT" == "ORIGINAL:Opus" ]]
jq -e '.source == "claude-code-statusline" and .five_hour.used_percentage == 1 and .seven_day.used_percentage == 97 and .five_hour_present == true and .seven_day_present == true' "$CAPTURE_CACHE" >/dev/null

# Inputs before the first API response have no rate_limits and must not erase the
# last valid official snapshot.
BEFORE_HASH="$(shasum -a 256 "$CAPTURE_CACHE" | awk '{print $1}')"
printf '{"model":{"display_name":"Opus"}}' | HOME="$TMP/home" AI_USAGE_CACHE_DIR="$TMP/cache" AI_USAGE_CLAUDE_STATUS_CACHE="$CAPTURE_CACHE" "$ROOT/claude-statusline-capture.sh" >/dev/null
AFTER_HASH="$(shasum -a 256 "$CAPTURE_CACHE" | awk '{print $1}')"
[[ "$BEFORE_HASH" == "$AFTER_HASH" ]]

# Settings integration preserves all existing settings and restores the exact
# previous statusLine object on uninstall.
CONFIG_HOME="$TMP/config-home"
mkdir -p "$CONFIG_HOME/.claude"
cp "$ROOT/claude-statusline-capture.sh" "$CONFIG_HOME/.claude/ai-usage-barometer-statusline.sh"
chmod +x "$CONFIG_HOME/.claude/ai-usage-barometer-statusline.sh"
cat > "$CONFIG_HOME/.claude/settings.json" <<JSON
{"theme":"dark","statusLine":{"type":"command","command":"$TMP/original-statusline.sh","padding":4,"refreshInterval":5}}
JSON
HOME="$CONFIG_HOME" "$ROOT/configure-claude-statusline.sh" install >/dev/null
jq -e --arg wrapper "$CONFIG_HOME/.claude/ai-usage-barometer-statusline.sh" '.theme == "dark" and .statusLine.command == $wrapper and .statusLine.padding == 4 and .statusLine.refreshInterval == 5' "$CONFIG_HOME/.claude/settings.json" >/dev/null
jq -e --arg original "$TMP/original-statusline.sh" '.command == $original and .padding == 4 and .refreshInterval == 5' "$CONFIG_HOME/.claude/ai-usage-barometer-statusline-backup.json" >/dev/null
HOME="$CONFIG_HOME" "$ROOT/configure-claude-statusline.sh" install >/dev/null
jq -e --arg original "$TMP/original-statusline.sh" '.command == $original' "$CONFIG_HOME/.claude/ai-usage-barometer-statusline-backup.json" >/dev/null
HOME="$CONFIG_HOME" "$ROOT/configure-claude-statusline.sh" uninstall >/dev/null
jq -e --arg original "$TMP/original-statusline.sh" '.theme == "dark" and .statusLine.command == $original and .statusLine.padding == 4 and .statusLine.refreshInterval == 5' "$CONFIG_HOME/.claude/settings.json" >/dev/null

# The Claude helper renders each official window independently and rolls a past
# reset locally to 0% used without inventing data before the reset.
CLAUDE_OUT="$(AI_USAGE_CLAUDE_STATUS_CACHE="$CAPTURE_CACHE" "$ROOT/claude-usage.sh")"
grep -q '^Claude 5h █████  7d ░░░░░$' <<< "$CLAUDE_OUT"
grep -q '^5h  ██████████  1% used$' <<< "$CLAUDE_OUT"
grep -q '^    99% left · resets in ' <<< "$CLAUDE_OUT"
grep -q '^7d  ░░░░░░░░░░  97% used$' <<< "$CLAUDE_OUT"
grep -q '^    3% left · resets in ' <<< "$CLAUDE_OUT"
grep -q 'official Claude Code rate_limits' <<< "$CLAUDE_OUT"

cat > "$TMP/cache/claude-seven-only.json" <<JSON
{"schema_version":2,"source":"claude-code-statusline","captured_at":$NOW,"five_hour_present":false,"seven_day_present":true,"five_hour":null,"seven_day":{"used_percentage":40,"resets_at":$RESET_7}}
JSON
SEVEN_ONLY="$(AI_USAGE_CLAUDE_STATUS_CACHE="$TMP/cache/claude-seven-only.json" "$ROOT/claude-usage.sh")"
[[ "$(head -n 1 <<< "$SEVEN_ONLY")" == 'Claude 7d ███░░' ]]
! grep -q '^5h ' <<< "$SEVEN_ONLY"

cat > "$TMP/cache/claude-past.json" <<JSON
{"schema_version":2,"source":"claude-code-statusline","captured_at":$NOW,"five_hour_present":true,"seven_day_present":false,"five_hour":{"used_percentage":100,"resets_at":1},"seven_day":null}
JSON
PAST_OUT="$(AI_USAGE_CLAUDE_STATUS_CACHE="$TMP/cache/claude-past.json" "$ROOT/claude-usage.sh")"
grep -q '^Claude 5h █████$' <<< "$PAST_OUT"
grep -q '^5h  ██████████  0% used$' <<< "$PAST_OUT"
grep -q '100% left · reset complete' <<< "$PAST_OUT"

WAIT_OUT="$(AI_USAGE_CLAUDE_STATUS_CACHE="$TMP/cache/missing.json" "$ROOT/claude-usage.sh")"
grep -q 'Waiting for official Claude Code usage data' <<< "$WAIT_OUT"
grep -q 'Open Claude Code and send one message' <<< "$WAIT_OUT"

# Unified menu bar: exact colours, independent Claude windows, no service names.
cp "$ROOT/claude-usage.sh" "$TMP/support/claude-usage.sh"
cp "$ROOT/tests/fixtures/codex-helper.sh" "$TMP/support/codex-usage.sh"
chmod +x "$TMP/support/"*.sh
OUT="$(run_plugin "$TMP/cache-plugin" "$CAPTURE_CACHE")"
FIRST="$(printf '%s\n' "$OUT" | head -n 1)"
SPEC="$TMP/cache-plugin/header-spec.tsv"
[[ "$FIRST" != *"Claude"* ]]
[[ "$FIRST" != *"Codex"* ]]
[[ "$FIRST" == *"image=VEVTVA=="* ]]
assert_spec_line "$SPEC" "#B54F02" "5h █████"
assert_spec_line "$SPEC" "#FF7045" "7d ░░░░░"
assert_spec_line "$SPEC" "#666666" "  │  "
assert_spec_line "$SPEC" "#4F7FA8" "7d ███░░"
grep -q '^5h  .*1% used.*color=#B54F02' <<< "$OUT"
grep -q '^7d  .*97% used.*color=#FF7045' <<< "$OUT"
grep -q '^Version v0.10.7' <<< "$OUT"

# No official Claude data: omit Claude from the macOS header while keeping its
# setup guidance inside the dropdown. Do not show a misleading warning gauge.
NO_CLAUDE="$(run_plugin "$TMP/cache-no-claude" "$TMP/cache/missing.json")"
NO_CLAUDE_SPEC="$TMP/cache-no-claude/header-spec.tsv"
! grep -q $'#B54F02\t' "$NO_CLAUDE_SPEC"
! grep -q $'#666666\t  │  ' "$NO_CLAUDE_SPEC"
assert_spec_line "$NO_CLAUDE_SPEC" "#4F7FA8" "7d ███░░"
grep -q 'Waiting for official Claude Code usage data' <<< "$NO_CLAUDE"

# Codex windows remain dynamic: the 5h bar appears as soon as the helper returns
# a 300-minute window and disappears when only the weekly window exists.
cat > "$TMP/support/codex-usage.sh" <<'CODEX'
#!/usr/bin/env bash
echo "Codex 5h ████░  7d ███░░"
echo "---"
echo "Codex usage"
echo "---"
echo "5h  ████████░░  20% used"
echo "7d  ██████░░░░  40% used"
echo "---"
CODEX
chmod +x "$TMP/support/codex-usage.sh"
BOTH="$(run_plugin "$TMP/cache-both" "$CAPTURE_CACHE")"
assert_spec_line "$TMP/cache-both/header-spec.tsv" "#4F7FA8" "5h ████░"
assert_spec_line "$TMP/cache-both/header-spec.tsv" "#4F7FA8" "7d ███░░"
grep -q '^5h  .*20% used.*color=#4F7FA8' <<< "$BOTH"

# Visibility settings still work.
env AI_USAGE_SUPPORT_DIR="$TMP/support" AI_USAGE_CACHE_DIR="$TMP/cache-toggle" "$ROOT/ai-usage.60s.sh" --toggle codex
TOGGLE="$(AI_USAGE_SUPPORT_DIR="$TMP/support" AI_USAGE_CACHE_DIR="$TMP/cache-toggle" AI_USAGE_CLAUDE_STATUS_CACHE="$CAPTURE_CACHE" AI_USAGE_HEADER_IMAGE_B64="VEVTVA==" AI_USAGE_HEADER_SPEC_DUMP="$TMP/cache-toggle/header-spec.tsv" "$ROOT/ai-usage.60s.sh")"
! grep -Fqx "$(printf '%s\t%s' '#666666' '  │  ')" "$TMP/cache-toggle/header-spec.tsv"
! grep -q '^Codex |' <<< "$TOGGLE"

# The built-in exact-colour PDF renderer still works without Xcode tools.
cp "$ROOT/tests/fixtures/codex-helper.sh" "$TMP/support/codex-usage.sh"
PDF_CACHE="$TMP/cache-pdf"
mkdir -p "$PDF_CACHE"
PDF_OUT="$(AI_USAGE_SUPPORT_DIR="$TMP/support" AI_USAGE_CACHE_DIR="$PDF_CACHE" AI_USAGE_CLAUDE_STATUS_CACHE="$CAPTURE_CACHE" AI_USAGE_HEADER_PDF_DUMP="$PDF_CACHE/header.pdf" SWIFTBAR_PLUGIN_PATH="$ROOT/ai-usage.60s.sh" "$ROOT/ai-usage.60s.sh")"
[[ "$(printf '%s\n' "$PDF_OUT" | head -n 1)" == *'image=JVBER'* ]]
[[ "$(head -c 4 "$PDF_CACHE/header.pdf")" == '%PDF' ]]
grep -a -q '/BaseFont /Helvetica' "$PDF_CACHE/header.pdf"
grep -a -q '0.7098 0.3098 0.0078 rg' "$PDF_CACHE/header.pdf"
grep -a -q '1.0000 0.4392 0.2706 rg' "$PDF_CACHE/header.pdf"
grep -a -q '0.3098 0.4980 0.6588 rg' "$PDF_CACHE/header.pdf"

# Privacy regression: the Claude implementation must not return to the old
# undocumented OAuth endpoint or read credentials/Keychain data.
! grep -R -E 'api/oauth/usage|Claude Code-credentials|\.credentials\.json|security find-generic-password' \
  "$ROOT/ai-usage.60s.sh" "$ROOT/claude-usage.sh" "$ROOT/claude-statusline-capture.sh" "$ROOT/install.sh"
grep -q 'rate_limits' "$ROOT/claude-statusline-capture.sh"
grep -q 'rate_limits' "$ROOT/claude-usage.sh"

# Installer migration test, including preservation/restoration of an existing
# Claude Code status line. Test mode skips Homebrew, SwiftBar and app launching.
INSTALL_HOME="$TMP/install-home"
mkdir -p "$INSTALL_HOME/.claude"
cat > "$INSTALL_HOME/.claude/settings.json" <<JSON
{"statusLine":{"type":"command","command":"$TMP/original-statusline.sh","padding":3},"theme":"dark"}
JSON
HOME="$INSTALL_HOME" \
AI_USAGE_TEST_MODE=1 AI_USAGE_LOCAL_SOURCE="$ROOT" \
SWIFTBAR_PLUGIN_DIR="$INSTALL_HOME/SwiftBar" \
  "$ROOT/install.sh" >/dev/null
[[ -x "$INSTALL_HOME/SwiftBar/claude-codex.60s.sh" ]]
[[ -x "$INSTALL_HOME/SwiftBar/.ai-usage-barometer/claude-usage.sh" ]]
[[ -x "$INSTALL_HOME/SwiftBar/.ai-usage-barometer/codex-usage.sh" ]]
[[ -x "$INSTALL_HOME/SwiftBar/.ai-usage-barometer/gemini-usage.sh" ]]
[[ -r "$INSTALL_HOME/SwiftBar/.ai-usage-barometer/settings.html" ]]
[[ -x "$INSTALL_HOME/SwiftBar/.ai-usage-barometer/update.sh" ]]
[[ -x "$INSTALL_HOME/.claude/ai-usage-barometer-statusline.sh" ]]
! grep -q ';;&' "$INSTALL_HOME/SwiftBar/.ai-usage-barometer/codex-usage.sh"
! grep -q ';;&' "$INSTALL_HOME/SwiftBar/.ai-usage-barometer/gemini-usage.sh"
jq -e --arg wrapper "$INSTALL_HOME/.claude/ai-usage-barometer-statusline.sh" '.theme == "dark" and .statusLine.command == $wrapper and .statusLine.padding == 3' "$INSTALL_HOME/.claude/settings.json" >/dev/null
HOME="$INSTALL_HOME" AI_USAGE_TEST_MODE=1 SWIFTBAR_PLUGIN_DIR="$INSTALL_HOME/SwiftBar" "$ROOT/uninstall.sh" >/dev/null
jq -e --arg original "$TMP/original-statusline.sh" '.theme == "dark" and .statusLine.command == $original and .statusLine.padding == 3' "$INSTALL_HOME/.claude/settings.json" >/dev/null

# Bundled Codex helper must remain compatible with macOS system Bash 3.2.
! grep -q ';;&' "$ROOT/codex-usage.sh"
! grep -q ';&' "$ROOT/codex-usage.sh"
grep -q 'https://chatgpt.com/backend-api/wham/usage' "$ROOT/codex-usage.sh"

# Bundled Gemini helper must remain compatible with macOS system Bash 3.2.
! grep -q ';;&' "$ROOT/gemini-usage.sh"
! grep -q ';&' "$ROOT/gemini-usage.sh"

# Gemini mock JSON test (userStatus single-window fallback)
GEMINI_RESET_FUTURE="$(date -u -v+2H '+%Y-%m-%dT%H:%M:%SZ' 2>/dev/null || date -u -d '+2 hours' '+%Y-%m-%dT%H:%M:%SZ' 2>/dev/null || echo "2099-01-01T00:00:00Z")"
GEMINI_RESET_WEEK="$(date -u -v+5d '+%Y-%m-%dT%H:%M:%SZ' 2>/dev/null || date -u -d '+5 days' '+%Y-%m-%dT%H:%M:%SZ' 2>/dev/null || echo "2099-01-06T00:00:00Z")"
cat > "$TMP/gemini-mock.json" <<JSON
{
  "userStatus": {
    "userTier": {"name": "Google AI Ultra"},
    "cascadeModelConfigData": {
      "clientModelConfigs": [
        {
          "modelId": "gemini-4-carbon-high",
          "label": "Gemini 4 Carbon (High)",
          "quotaInfo": {
            "remainingFraction": 0.85,
            "resetTime": "$GEMINI_RESET_FUTURE"
          }
        }
      ]
    }
  }
}
JSON
GEMINI_MOCK_OUT="$(HOME="$TMP/home" GEMINI_USAGE_TEST_JSON="$TMP/gemini-mock.json" "$ROOT/gemini-usage.sh")"
grep -q '^Gemini 5h' <<< "$GEMINI_MOCK_OUT"
grep -q '15% used' <<< "$GEMINI_MOCK_OUT"
grep -q '85% left' <<< "$GEMINI_MOCK_OUT"

# Gemini Antigravity 2.x RetrieveUserQuotaSummary 2-window (5h -> 1w) test
cat > "$TMP/gemini-quota-summary.json" <<JSON
{
  "response": {
    "groups": [
      {
        "displayName": "Gemini Models",
        "buckets": [
          {
            "bucketId": "gemini-weekly",
            "window": "weekly",
            "remainingFraction": 0.84,
            "resetTime": "$GEMINI_RESET_WEEK"
          },
          {
            "bucketId": "gemini-5h",
            "window": "5h",
            "remainingFraction": 0.96,
            "resetTime": "$GEMINI_RESET_FUTURE"
          }
        ]
      }
    ]
  }
}
JSON
GEMINI_Q_OUT="$(HOME="$TMP/home" GEMINI_USAGE_TEST_JSON="$TMP/gemini-quota-summary.json" "$ROOT/gemini-usage.sh")"
grep -q '^Gemini 5h █████  1w ████░' <<< "$GEMINI_Q_OUT"
grep -q '^5h   ██████████   4% used' <<< "$GEMINI_Q_OUT"
grep -q '^1w   ████████░░   16% used' <<< "$GEMINI_Q_OUT"

# Gemini Antigravity 2.x daemon/hub_*.json live endpoint discovery + --force cache bypass test
rm -f "$TMP/daemon.port"
python3 - "$TMP/daemon.port" "$TMP/gemini-quota-summary.json" <<'PYSERVER' &
import http.server, json, sys
port_file = sys.argv[1]
qpath = sys.argv[2]
with open(qpath) as f:
    qbody = f.read().encode("utf-8")
ubody = json.dumps({"userStatus": {"userTier": {"name": "Google AI Ultra"}}}).encode("utf-8")

class Handler(http.server.BaseHTTPRequestHandler):
    def log_message(self, *args): pass
    def do_POST(self):
        clen = int(self.headers.get("Content-Length", "0") or 0)
        if clen > 0:
            self.rfile.read(clen)
        if self.headers.get("x-codeium-csrf-token") != "test-csrf-token":
            self.send_response(403); self.end_headers(); return
        resp = qbody if "RetrieveUserQuotaSummary" in self.path else ubody
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(resp)))
        self.end_headers()
        self.wfile.write(resp)

class FastHTTPServer(http.server.HTTPServer):
    def server_bind(self):
        http.server.socketserver.TCPServer.server_bind(self)
        self.server_name = "127.0.0.1"
        self.server_port = self.server_address[1]

srv = FastHTTPServer(("127.0.0.1", 0), Handler)
srv.timeout = 5
with open(port_file + ".tmp", "w") as pf:
    pf.write(str(srv.server_address[1]))
import os
os.replace(port_file + ".tmp", port_file)
srv.handle_request()
srv.handle_request()
PYSERVER
SRV_PID=$!
for _ in {1..100}; do [[ -s "$TMP/daemon.port" ]] && break; sleep 0.05; done
DAEMON_PORT="$(cat "$TMP/daemon.port")"
mkdir -p "$TMP/daemon" "$TMP/home/.cache/gemini-usage-barometer"
cat > "$TMP/daemon/hub_${DAEMON_PORT}.json" <<JSON
{"pid": $$, "httpPort": $DAEMON_PORT, "lsVersion": "2.34.0", "csrfToken": "test-csrf-token"}
JSON
# Seed stale cache (<180s old) and verify --force bypasses it to read live Antigravity 2.x daemon
cat > "$TMP/home/.cache/gemini-usage-barometer/usage.json" <<JSON
{"source":"state.vscdb","fetched_at":$(date +%s),"plan":"Google AI","primary":{"label":"5h","used_percent":0,"resets_at":0},"secondary":null}
JSON
DAEMON_JSON="$(HOME="$TMP/home" ANTIGRAVITY_DAEMON_DIR="$TMP/daemon" ANTIGRAVITY_DAEMON_ONLY=1 "$ROOT/gemini-usage.sh" --json --force)"
wait "$SRV_PID" 2>/dev/null || true
jq -e '.source == "live" and .plan == "Google AI Ultra" and .primary.label == "5h" and .primary.used_percent == 4 and .secondary.label == "1w" and .secondary.used_percent == 16' <<< "$DAEMON_JSON" >/dev/null

# Security regression: tokens must never be passed on curl CLI argv (ps -ax exposure),
# and predictable shared /tmp log paths must not be used.
! grep -E -- '-H "Authorization: Bearer \$|x-codeium-csrf-token: \{|refresh_token\\":\\"\$' \
  "$ROOT/claude-codex.60s.sh" "$ROOT/codex-usage.sh" "$ROOT/gemini-usage.sh"
! grep -q '/tmp/ai-usage-barometer-update.log' "$ROOT/claude-codex.60s.sh"

# Codex live HTTP fetch via ps-safe curl -K - stdin config
rm -f "$TMP/codex.port"
python3 - "$TMP/codex.port" <<'PYCODEX' &
import http.server, json, os, sys, time
port_file = sys.argv[1]
now = int(time.time())
body = json.dumps({
    "plan_type": "pro",
    "rate_limit": {
        "primary_window": {"used_percent": 12, "limit_window_seconds": 18000, "reset_at": now + 3600},
        "secondary_window": {"used_percent": 34, "limit_window_seconds": 604800, "reset_at": now + 86400},
    }
}).encode("utf-8")

class Handler(http.server.BaseHTTPRequestHandler):
    def log_message(self, *args): pass
    def do_GET(self):
        if self.headers.get("Authorization") != "Bearer test-codex-secret" or self.headers.get("ChatGPT-Account-Id") != "acct-42":
            self.send_response(401); self.end_headers(); return
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.end_headers()
        self.wfile.write(body)

class FastHTTPServer(http.server.HTTPServer):
    def server_bind(self):
        http.server.socketserver.TCPServer.server_bind(self)
        self.server_name = "127.0.0.1"
        self.server_port = self.server_address[1]

srv = FastHTTPServer(("127.0.0.1", 0), Handler)
srv.timeout = 5
with open(port_file + ".tmp", "w") as pf:
    pf.write(str(srv.server_address[1]))
os.replace(port_file + ".tmp", port_file)
srv.handle_request()
PYCODEX
CODEX_SRV_PID=$!
for _ in {1..100}; do [[ -s "$TMP/codex.port" ]] && break; sleep 0.05; done
CODEX_PORT="$(cat "$TMP/codex.port")"
mkdir -p "$TMP/codex-home"
cat > "$TMP/codex-home/auth.json" <<'JSON'
{"tokens":{"access_token":"test-codex-secret","account_id":"acct-42"}}
JSON
CODEX_LIVE_OUT="$(HOME="$TMP/home" CODEX_HOME="$TMP/codex-home" CODEX_USAGE_ENDPOINT="http://127.0.0.1:$CODEX_PORT/wham/usage" CODEX_USAGE_ALLOW_NON_OPENAI_ENDPOINT=1 "$ROOT/codex-usage.sh" --force)"
wait "$CODEX_SRV_PID" 2>/dev/null || true
grep -q '^5h   █████████░   12% used' <<< "$CODEX_LIVE_OUT"
grep -q '^7d   ███████░░░   34% used' <<< "$CODEX_LIVE_OUT"

# Verify claude-codex.60s.sh --json includes Claude, Codex, Gemini
JSON_OUT="$(HOME="$TMP/home" CODEX_HELPER="$ROOT/tests/fixtures/codex-helper.sh" GEMINI_HELPER="$ROOT/tests/fixtures/gemini-helper.sh" "$ROOT/claude-codex.60s.sh" --json)"
jq -e '.services | map(.name) == ["Claude", "Codex", "Gemini"]' <<< "$JSON_OUT" >/dev/null
jq -e '.services[] | select(.name == "Gemini") | .windows[0].label == "5h" and .windows[0].color == "#158F6A"' <<< "$JSON_OUT" >/dev/null

# Security regression: 0600 file permissions (umask 077), settings.html CSP, and hostile CRLF/quote JSON safety
grep -q 'http-equiv="Content-Security-Policy"' "$ROOT/settings.html"
grep -q 'rel="noopener noreferrer"' "$ROOT/settings.html"
PERM_HOME="$TMP/perm-home"
HOME="$PERM_HOME" "$ROOT/claude-codex.60s.sh" --set gemini_on 1 >/dev/null
[[ "$(stat -f '%Lp' "$PERM_HOME/.cache/claude-codex-bar/gemini_on")" == "600" ]]

cat > "$TMP/hostile-codex.sh" <<'HOSTILE'
#!/usr/bin/env bash
printf 'Codex 5h ████░\r\n---\r\n5h  ████████░░  20%% used\r\n    80%% left · resets in 1h "soon"\\now\r\nCredits: $12.50 "promo"\r\n'
HOSTILE
chmod +x "$TMP/hostile-codex.sh"
HOME="$PERM_HOME" "$ROOT/claude-codex.60s.sh" --set codex_on 1 >/dev/null
HOSTILE_JSON="$(HOME="$PERM_HOME" CODEX_HELPER="$TMP/hostile-codex.sh" GEMINI_HELPER="$ROOT/tests/fixtures/gemini-helper.sh" "$ROOT/claude-codex.60s.sh" --json)"
jq -e '.services[] | select(.name == "Codex") | (.credits | contains("\"promo\"")) and (.windows[0].resets | contains("\"soon\""))' <<< "$HOSTILE_JSON" >/dev/null

# Security & fast-path regressions (v0.10.6):
# 1. Fail-closed notarization + Team ID gate in install-app.sh (no quarantine bypass; absolute paths for minimal PATH)
! grep -q 'xattr -dr com.apple.quarantine' "$ROOT/install-app.sh"
grep -q 'NCPKFUCRCS' "$ROOT/install-app.sh"
grep -q '/usr/sbin/spctl' "$ROOT/install-app.sh"
grep -q '/usr/bin/codesign' "$ROOT/install-app.sh"

# 2. Strict SemVer validation rejects poisoned latest_release values
printf 'v9.9.9" & do shell script "id\n' > "$PERM_HOME/.cache/claude-codex-bar/latest_release"
POISON_JSON="$(HOME="$PERM_HOME" AI_USAGE_UPDATE_CHECK=1 CODEX_HELPER="$TMP/hostile-codex.sh" GEMINI_HELPER="$ROOT/tests/fixtures/gemini-helper.sh" "$ROOT/claude-codex.60s.sh" --json)"
jq -e '(.update.latest == "" or (.update.latest | test("^v?[0-9]+\\.[0-9]+\\.[0-9]+$"))) and (.update.latest | contains("9.9.9") | not) and (.update.latest | contains("do shell script") | not)' <<< "$POISON_JSON" >/dev/null
# Also ensure the poisoned value was never preserved in latest_release
! grep -q 'do shell script' "$PERM_HOME/.cache/claude-codex-bar/latest_release"

# 3. Direct JSON fast-path with real gemini-usage.sh (skips second Python formatter)
FAST_GM_JSON="$(HOME="$PERM_HOME" GEMINI_USAGE_TEST_JSON="$TMP/gemini-quota-summary.json" CODEX_HELPER="$ROOT/tests/fixtures/codex-helper.sh" GEMINI_HELPER="$ROOT/gemini-usage.sh" "$ROOT/claude-codex.60s.sh" --json)"
jq -e '.services[] | select(.name == "Gemini") | ([.windows[].label] == ["5h", "1w"]) and ([.windows[].left] == [96, 84]) and (.windows[0].resets | length > 0) and (.windows[1].resets | length > 0)' <<< "$FAST_GM_JSON" >/dev/null

# 4. Deterministic relaunch handshake & stuck auto_updated_version cohort recovery (v0.10.7)
grep -q '/usr/bin/pgrep -x AIUsageBarometer' "$ROOT/install-app.sh"
printf 'v0.10.6\n' > "$PERM_HOME/.cache/claude-codex-bar/auto_updated_version"
printf 'v0.10.8\n' > "$PERM_HOME/.cache/claude-codex-bar/latest_release"
COHORT_JSON="$(HOME="$PERM_HOME" AI_USAGE_UPDATE_CHECK=1 CODEX_HELPER="$TMP/hostile-codex.sh" GEMINI_HELPER="$ROOT/tests/fixtures/gemini-helper.sh" "$ROOT/claude-codex.60s.sh" --json)"
jq -e '.update.available == true and .update.latest == "v0.10.8"' <<< "$COHORT_JSON" >/dev/null

# Documentation: one-line installer first, all services named in every
# README language, the English-only UI explained, and no claim that Warming up
# is fabricated as 100%.
READMES=(
  README.md README.ja.md README.es.md README.ar.md README.fr.md README.de.md
  README.zh.md README.ko.md README.pt.md README.nl.md README.it.md README.vi.md
  README.id.md README.th.md
)
for readme in "${READMES[@]}"; do
  [[ -f "$ROOT/$readme" ]]
  grep -q 'raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/install-app.sh' "$ROOT/$readme"
  ! grep -qi 'SwiftBar' "$ROOT/$readme"
  grep -q 'Claude' "$ROOT/$readme"
  grep -q 'Codex' "$ROOT/$readme"
  grep -q 'Gemini' "$ROOT/$readme"
  grep -q '\*\*⚙ Display settings\*\*' "$ROOT/$readme"
  grep -q '14' "$ROOT/$readme"
  ! grep -q 'Warming up.*100% left' "$ROOT/$readme"
done

echo "All tests passed."
