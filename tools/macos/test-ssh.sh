#!/usr/bin/env bash
set -euo pipefail

echo "================================================================================"
echo "         Humbled Phase 5 - End-to-End SSH Authentication (macOS)                "
echo "================================================================================"

cargo test -p humbled-integration-tests --test ssh_agent_tests
echo "PHASE 5 TESTS PASSED!"
