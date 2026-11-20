#!/usr/bin/env bash
set -euo pipefail

echo "================================================================================"
echo "               Humbled Proof of Concept - Environment Doctor (Linux/WSL)       "
echo "================================================================================"

pass=0
fail=0

check() {
    local name="$1"
    shift
    if "$@" >/dev/null 2>&1; then
        echo -e "[PASS] $name"
        pass=$((pass + 1))
    else
        echo -e "[FAIL] $name"
        fail=$((fail + 1))
    fi
}

check "Rust Compiler (rustc)" rustc --version
check "Cargo" cargo --version
check "Git" git --version
check "OpenSSH Client (ssh)" ssh -V
check "OpenSSH Agent (ssh-add)" which ssh-add
check "Python 3" python3 --version
check "Docker" docker version
check "Upstream bio-sim clone" test -d ".ai/references/bio-sim/.git"
check "Upstream xous-core clone" test -d ".ai/references/xous-core/.git"
check "Waveform: smoke-trace.fst" test -f "tools/simulator/smoke-trace.fst"
check "Waveform: blink-trace.fst" test -f "tools/simulator/blink-trace.fst"

echo "================================================================================"
echo "DOCTOR SUMMARY: $pass PASSED, $fail FAILED"
if [ "$fail" -eq 0 ]; then
    exit 0
else
    exit 1
fi
