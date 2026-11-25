#!/usr/bin/env bash
set -euo pipefail

echo "================================================================================"
echo "               Humbled Phase 1 - BIO Simulator Verification (macOS)             "
echo "================================================================================"

mkdir -p tools/simulator

smoke_json='{
    "sim": { "max_cycles": 1000, "trace": "/work/trace.fst", "clock_period_ns": 10 },
    "bio": { "fifo_depth": 8, "num_gpio": 32 },
    "test": { "type": "smoke", "name": "apb_self_test" }
}'

echo "[TEST-BIO] Executing smoke test..."
cid=$(docker create -i ghcr.io/baochip/bio-sim:latest /dev/stdin)
trap 'docker rm -f "$cid" >/dev/null 2>&1 || true' EXIT
echo "$smoke_json" | docker start -i "$cid" | tee /tmp/smoke.log
docker cp "$cid:/work/trace.fst" tools/simulator/smoke-trace.fst || true

if grep -q "sfr_cfginfo @0x04 = 0x10000408 -> PASS" /tmp/smoke.log || grep -q "PASS" /tmp/smoke.log; then
    echo "[PASS] Smoke test verified!"
else
    echo "[FAIL] Smoke test failed!"
    exit 1
fi
