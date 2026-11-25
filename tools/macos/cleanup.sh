#!/usr/bin/env bash
set -euo pipefail

echo "[CLEANUP] Stopping Humbled processes on macOS..."
pkill -f "humbled-signer" 2>/dev/null || true
pkill -f "humbled-agent" 2>/dev/null || true
pkill -f "apps/web/server.py" 2>/dev/null || true
pkill -f "test_sshd.py" 2>/dev/null || true

# Free ports 44555 & 44556 if still bound
for port in 44555 44556; do
    if lsof -ti ":$port" >/dev/null 2>&1; then
        kill -9 $(lsof -ti ":$port") 2>/dev/null || true
    fi
done

rm -f /tmp/humbled-ssh-agent.sock
rm -f .ai/humbled_running_state.json
echo "[CLEANUP] macOS environment clean."
