#!/usr/bin/env bash
set -euo pipefail

echo "================================================================================"
echo "               Humbled Phase 2 & 3 - Xous Hosted Verification (macOS)           "
echo "================================================================================"

cargo build --bin humbled-signer --bin humbled-xous-bridge

port=44555
target/debug/humbled-signer --listen "127.0.0.1:$port" --comment "macos-test@humbled" &
signer_pid=$!
trap 'kill -9 "$signer_pid" >/dev/null 2>&1 || true' EXIT
sleep 1

echo "[TEST 1] Ping Request / Reply Verification..."
target/debug/humbled-xous-bridge --ping --target "127.0.0.1:$port"

echo "[TEST 2] Service Information & Capabilities Query..."
target/debug/humbled-xous-bridge --info --target "127.0.0.1:$port"

echo "[TEST 3] Ed25519 Signing & Independent Verification..."
target/debug/humbled-xous-bridge --test-sign --target "127.0.0.1:$port"

echo "PHASE 2 & 3 VERIFICATION PASSED!"
