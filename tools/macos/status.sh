#!/usr/bin/env bash
set -euo pipefail

echo "================================================================================"
echo "                   Humbled macOS Service Status                                 "
echo "================================================================================"

echo "Active Humbled Processes:"
pgrep -fl "humbled-|apps/web/server.py" || echo "  (No running Humbled processes)"

echo ""
echo "Listening Ports:"
lsof -iTCP:44555,44556 -sTCP:LISTEN -n -P || echo "  (Ports 44555 & 44556 not bound)"

echo ""
echo "SSH Agent Socket (/tmp/humbled-ssh-agent.sock):"
if [ -S "/tmp/humbled-ssh-agent.sock" ]; then
    echo "  [FOUND] Socket file exists."
    SSH_AUTH_SOCK="/tmp/humbled-ssh-agent.sock" ssh-add -l 2>/dev/null || echo "  (Agent not responding)"
else
    echo "  [NOT FOUND] Socket file does not exist."
fi
