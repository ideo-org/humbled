#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
SOCK_PATH="${HUMBLED_SSH_SOCK:-/tmp/humbled-ssh-agent.sock}"
SIGNER_ADDR="${HUMBLED_SIGNER_ADDR:-127.0.0.1:44555}"
HTTP_ADDR="${HUMBLED_HTTP_ADDR:-127.0.0.1:9999}"
WEB_DIR="$REPO_ROOT/apps/web2/build"
RUNTIME_DIR="$REPO_ROOT/.ai"
mkdir -p "$RUNTIME_DIR" "$HOME/.humbled/keys"

cmd="${1:-status}"

stop_stack() {
    pkill -f "humbled-signer" 2>/dev/null || true
    pkill -f "humbled-agent" 2>/dev/null || true
    pkill -f "apps/web/server.py" 2>/dev/null || true
    rm -f "$SOCK_PATH"
    echo "[humbled] Stopped host signer & ssh-agent."
}

start_stack() {
    stop_stack
    cd "$REPO_ROOT"

    cargo build -p humbled-signer -p humbled-agent
    if [[ ! -f "$WEB_DIR/index.html" ]]; then
        bun run --cwd apps/web2 build:static
    fi

    SIGNER_BIN="$REPO_ROOT/target/debug/humbled-signer"
    AGENT_BIN="$REPO_ROOT/target/debug/humbled-agent"

    SIGNER_ARGS=(--listen "$SIGNER_ADDR" --no-totp)
    PORT=$(ls -1 /dev/cu.usbmodem* /dev/ttyACM* 2>/dev/null | head -n 1 || true)
    if [[ -n "$PORT" ]]; then
        echo "[humbled] Detected Baochip USB-C serial: $PORT"
        SIGNER_ARGS+=(--serial "$PORT")
    else
        echo "[humbled] No USB-C Baochip detected — starting signer in software mode (--hardware disabled)."
    fi

    "$SIGNER_BIN" "${SIGNER_ARGS[@]}" >"$RUNTIME_DIR/humbled-signer.log" 2>&1 &
    SIGNER_PID=$!

    for _ in $(seq 1 30); do
        if lsof -nP -iTCP:44555 -sTCP:LISTEN >/dev/null 2>&1; then
            break
        fi
        sleep 0.2
    done

    "$AGENT_BIN" \
        --signer "$SIGNER_ADDR" \
        --socket "$SOCK_PATH" \
        --http-listen "$HTTP_ADDR" \
        --web-dir "$WEB_DIR" \
        --web-ui "http://$HTTP_ADDR" \
        >"$RUNTIME_DIR/humbled-agent.log" 2>&1 &
    AGENT_PID=$!

    for _ in $(seq 1 30); do
        if [[ -S "$SOCK_PATH" ]]; then
            break
        fi
        sleep 0.2
    done

    echo ""
    echo "[humbled] Stack active:"
    echo "  signer PID : $SIGNER_PID (logs: .ai/humbled-signer.log)"
    echo "  agent  PID : $AGENT_PID (logs: .ai/humbled-agent.log)"
    echo "  SSH socket : $SOCK_PATH"
    echo "  Web UI     : http://$HTTP_ADDR/"
    echo ""
    echo "Use with stock OpenSSH:"
    echo "  export SSH_AUTH_SOCK=\"$SOCK_PATH\""
    echo "  ssh-add -l"
}

status_stack() {
    echo "Running Humbled processes:"
    pgrep -fl "humbled-signer|humbled-agent" || echo "  (none running)"
    echo ""
    echo "USB serial devices:"
    ls -1 /dev/cu.usbmodem* /dev/ttyACM* 2>/dev/null || echo "  (none attached)"
    echo ""
    echo "SSH agent socket ($SOCK_PATH):"
    if [[ -S "$SOCK_PATH" ]]; then
        SSH_AUTH_SOCK="$SOCK_PATH" ssh-add -l || true
    else
        echo "  (not listening)"
    fi
}

case "$cmd" in
    up|start) start_stack ;;
    down|stop) stop_stack ;;
    status) status_stack ;;
    *)
        echo "Usage: $0 {up|down|status}" >&2
        exit 1
        ;;
esac
