<#
.SYNOPSIS
    Humbled v0.2 Verification Master Suite
    Executes:
    1. 18/18 Rust protocol, session, and isolation acceptance tests
    2. 4/4 Live end-to-end OpenSSH client authentication tests (loopback + remote point-llm)
#>

$ErrorActionPreference = "Continue"

Write-Host "================================================================================" -ForegroundColor Cyan
Write-Host "         Humbled v0.2 - Complete Acceptance & Live Verification Suite          " -ForegroundColor Cyan
Write-Host "================================================================================" -ForegroundColor Cyan

$env:PATH = "N:\Apps\scoop\shims;N:\Apps\scoop\apps\mingw\current\bin;C:\Users\hiro\.cargo\bin;" + $env:PATH

# 1. Run Rust Acceptance Suite
Write-Host "`n[STEP 1/2] Running v0.2 Acceptance Test Suite (18 Scenarios)..." -ForegroundColor Yellow
$testOut = & cargo test --test v02_acceptance_tests -- --nocapture 2>&1
Write-Host "$testOut"

if ($LASTEXITCODE -ne 0 -or ("$testOut" -notmatch "18 passed")) {
    Write-Host "`n[FAIL] Rust v0.2 Acceptance Test Suite failed!" -ForegroundColor Red
    exit 1
}
Write-Host "[PASS] All 18 Rust v0.2 Acceptance Tests Passed!" -ForegroundColor Green

# 2. Run Live OpenSSH Client Verification Suite
Write-Host "`n[STEP 2/2] Running Live OpenSSH Client End-to-End Verification..." -ForegroundColor Yellow
& python -u tools/windows/verify-v02-live-ssh.py

if ($LASTEXITCODE -ne 0) {
    Write-Host "`n[FAIL] Live OpenSSH Verification failed!" -ForegroundColor Red
    exit 1
}

Write-Host "`n================================================================================" -ForegroundColor Green
Write-Host " [SUCCESS] ALL HUMBLED V0.2 ACCEPTANCE & LIVE END-TO-END TESTS PASSED (22/22)!  " -ForegroundColor Green
Write-Host "================================================================================" -ForegroundColor Green
exit 0
