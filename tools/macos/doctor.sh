#!/usr/bin/env bash
set -euo pipefail

echo "================================================================================"
echo "               Humbled Proof of Concept - Environment Doctor (macOS)            "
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
check "Task Runner (task)" which task
check "Node.js / Bun" which bun || which node

echo "================================================================================"
echo "DOCTOR SUMMARY: $pass PASSED, $fail FAILED"
if [ "$fail" -eq 0 ]; then
    exit 0
else
    exit 1
fi
