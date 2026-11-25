#!/usr/bin/env bash
set -euo pipefail

echo "================================================================================"
echo "               Humbled Proof of Concept - Bootstrap (Linux/WSL)               "
echo "================================================================================"

mkdir -p .ai/references

if [ ! -d ".ai/references/bio-sim/.git" ]; then
    echo "[BOOTSTRAP] Cloning bio-sim..."
    git clone https://github.com/baochip/bio-sim.git .ai/references/bio-sim
    git -C .ai/references/bio-sim checkout 7e9c9615e1c900c7ddae1c4645a87078b217abc3
fi

if [ ! -d ".ai/references/xous-core/.git" ]; then
    echo "[BOOTSTRAP] Cloning xous-core..."
    git clone https://github.com/betrusted-io/xous-core.git .ai/references/xous-core
    git -C .ai/references/xous-core checkout 31fbe2306db5bc2df737b12369e350f1a1eec58b
fi

echo "[BOOTSTRAP] Pulling simulator container..."
docker pull ghcr.io/baochip/bio-sim:latest

echo "[BOOTSTRAP] Building Humbled workspace..."
cargo build --workspace
cargo test --workspace

echo "BOOTSTRAP COMPLETED SUCCESSFULLY!"
