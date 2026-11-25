#!/usr/bin/env bash
set -euo pipefail

echo "[CLEANUP] Stopping Humbled processes..."
pkill -f "humbled-signer" || true
pkill -f "humbled-agent" || true
pkill -f "apps/web/server.py" || true
pkill -f "test_sshd.py" || true

rm -f /tmp/humbled-ssh-agent.sock
rm -f .ai/humbled_running_state.json
echo "[CLEANUP] Environment clean."
