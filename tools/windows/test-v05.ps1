# Humbled v0.5 Master Acceptance Test Suite (PRD v0.5)
# Verifies automated TOTP augmentation, dual-factor owner authentication,
# unified protection for SSH signing and bounded admin sessions,
# replay prevention across restarts, attempt throttling, and zero secret exposure.

$ErrorActionPreference = "Stop"
$env:PATH = "C:\Users\hiro\scoop\shims;C:\Users\hiro\.cargo\bin;" + $env:PATH

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$BaseDir = Split-Path -Parent (Split-Path -Parent $ScriptDir)
Set-Location $BaseDir

Write-Host "================================================================================" -ForegroundColor Cyan
Write-Host "   HUMBLED v0.5 MASTER ACCEPTANCE TEST SUITE" -ForegroundColor Cyan
Write-Host "   Automated TOTP Augmentation for Owner Authentication" -ForegroundColor Cyan
Write-Host "================================================================================" -ForegroundColor Cyan

$FailedSuites = @()

# 1. Suite 1: Full Workspace Regression Tests (Protocol, Signer, Agent, Support)
Write-Host "`n>>> RUNNING SUITE 1: Full Rust Workspace Unit & Integration Tests..." -ForegroundColor Magenta
try {
    cargo test --workspace
    if ($LASTEXITCODE -ne 0) { throw "Cargo test failed with exit code $LASTEXITCODE" }
    Write-Host "[PASS] Suite 1: Full Workspace Tests Passed!" -ForegroundColor Green
} catch {
    Write-Host "[-] Suite 1 FAILED: $_" -ForegroundColor Red
    $FailedSuites += "Suite 1: Workspace Tests"
}

# 2. Suite 2: PRD v0.5 19-Case Master Acceptance Matrix
Write-Host "`n>>> RUNNING SUITE 2: PRD v0.5 Section 13 Acceptance Matrix (19 Test Cases)..." -ForegroundColor Magenta
try {
    cargo test --test v05_acceptance_tests -- --nocapture
    if ($LASTEXITCODE -ne 0) { throw "v05 acceptance tests failed with exit code $LASTEXITCODE" }
    Write-Host "[PASS] Suite 2: All 19 PRD v0.5 Acceptance Tests Passed!" -ForegroundColor Green
} catch {
    Write-Host "[-] Suite 2 FAILED: $_" -ForegroundColor Red
    $FailedSuites += "Suite 2: v0.5 Acceptance Tests"
}

# 3. Suite 3: Provisioning & Rotation Tooling
Write-Host "`n>>> RUNNING SUITE 3: Development Seed Provisioning & Rotation Lifecycle..." -ForegroundColor Magenta
try {
    $tempConfig = Join-Path $BaseDir "target\suite3_test_config.toml"
    python "$BaseDir\tools\development-enrollment\enroll.py" --path $tempConfig --force
    if ($LASTEXITCODE -ne 0) { throw "Enrollment failed with exit code $LASTEXITCODE" }

    python "$BaseDir\tools\development-enrollment\rotate.py" --path $tempConfig
    if ($LASTEXITCODE -ne 0) { throw "Rotation failed with exit code $LASTEXITCODE" }

    Remove-Item $tempConfig -ErrorAction SilentlyContinue
    Write-Host "[PASS] Suite 3: Provisioning & Rotation Lifecycle Passed!" -ForegroundColor Green
} catch {
    Write-Host "[-] Suite 3 FAILED: $_" -ForegroundColor Red
    $FailedSuites += "Suite 3: Provisioning & Rotation"
}

Write-Host "`n================================================================================" -ForegroundColor Cyan
if ($FailedSuites.Count -eq 0) {
    Write-Host "   ALL HUMBLED v0.5 VERIFICATION SUITES PASSED (100% GREEN)!" -ForegroundColor Green
    Write-Host "   Automated TOTP Augmentation: VERIFIED authoritatively." -ForegroundColor Green
    Write-Host "   Hardware Private Key Isolation: VERIFIED intact." -ForegroundColor Green
    Write-Host "================================================================================" -ForegroundColor Cyan
} else {
    Write-Host "   FAILURES DETECTED in the following suites:" -ForegroundColor Red
    foreach ($f in $FailedSuites) {
        Write-Host "     - $f" -ForegroundColor Red
    }
    Write-Host "================================================================================" -ForegroundColor Red
    exit 1
}
