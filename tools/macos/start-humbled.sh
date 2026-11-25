#!/usr/bin/env bash
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
repo_root="$(cd "$script_dir/../.." && pwd)"
cd "$repo_root"

comment="${1:-humbled-primary@chip}"
port="${2:-44555}"
web_port="${3:-44556}"
secret_char="${4:-K}"
socket_path="${5:-/tmp/humbled-ssh-agent.sock}"

echo "================================================================================"
echo "HUMBLED v0.3 — HARDWARE-ENFORCED SSH (MACOS)"
echo "Your laptop can ask. The chip decides."
echo "================================================================================"

# Stop any running processes first (clean slate)
"$script_dir/cleanup.sh" >/dev/null 2>&1 || true

# Ensure web2 build exists
if [ ! -f "apps/web2/build/index.html" ]; then
    echo "[*] Building SvelteKit web2 client..."
    (cd apps/web2 && (bun run build 2>/dev/null || npm run build))
fi

echo "[*] Starting Humbled Signer Service on 127.0.0.1:$port (secret-char: '$secret_char')..."
target/debug/humbled-signer --listen "127.0.0.1:$port" --secret-char "$secret_char" --comment "$comment" &
signer_pid=$!
sleep 0.8

echo "[*] Starting Humbled Web UI Server (web2) on http://127.0.0.1:$web_port/..."
python3 apps/web/server.py --port "$web_port" --signer "127.0.0.1:$port" --client "web2" &
web_pid=$!
sleep 0.8

echo "[*] Starting Humbled SSH-Agent Adapter (Unix socket: $socket_path)..."
target/debug/humbled-agent --signer "127.0.0.1:$port" --socket "$socket_path" --web-ui "http://127.0.0.1:$web_port" &
agent_pid=$!
sleep 0.8

# Retrieve active public key
target/debug/humbled-xous-bridge --info --target "127.0.0.1:$port" || true

echo ""
echo "================================================================================"
echo "[SUCCESS] Humbled stack is active on macOS!"
echo "Signer PID:  $signer_pid (tcp://127.0.0.1:$port)"
echo "Web UI PID:  $web_pid (http://127.0.0.1:$web_port/)"
echo "Agent PID:   $agent_pid (socket: $socket_path)"
echo ""
echo "To use with OpenSSH in your current shell, run:"
echo "    export SSH_AUTH_SOCK=\"$socket_path\""
echo "    ssh-add -l"
echo "    ssh user@target-host"
echo ""
echo "To stop the stack: task down:mac (or ./tools/macos/cleanup.sh)"
echo "================================================================================"
