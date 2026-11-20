#!/usr/bin/env bash
set -euo pipefail

comment="${1:-humbled-hosted@xous}"
port="${2:-44555}"

pkill -f "humbled-signer" || true
pkill -f "humbled-agent" || true

echo "Starting Humbled Signer Service on 127.0.0.1:$port..."
target/debug/humbled-signer --listen "127.0.0.1:$port" --comment "$comment" &
signer_pid=$!
sleep 1

echo "Starting Humbled Agent Adapter (TCP 127.0.0.1:44557)..."
target/debug/humbled-agent --signer "127.0.0.1:$port" --tcp "127.0.0.1:44557" &
agent_pid=$!
sleep 1

target/debug/humbled-xous-bridge --info --target "127.0.0.1:$port"
echo "Signer PID: $signer_pid, Agent PID: $agent_pid"
echo "To stop: ./tools/linux/cleanup.sh"
