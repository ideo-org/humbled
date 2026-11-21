# Humbled v0.3 Master Acceptance Test Suite
# Runs all verification suites across v0.2 regressions, contract validation,
# VM-hosted web2, and simulated ESP32 embedded bridge.

$ErrorActionPreference = "Stop"
$env:PATH = "N:\Apps\scoop\shims;N:\Apps\scoop\persist\bun\bin;C:\Program Files\nodejs;C:\Users\hiro\.cargo\bin;" + $env:PATH

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$BaseDir = Split-Path -Parent (Split-Path -Parent $ScriptDir)
Set-Location $BaseDir

Write-Host "================================================================================" -ForegroundColor Cyan
Write-Host "   HUMBLED v0.3 MASTER ACCEPTANCE TEST SUITE" -ForegroundColor Cyan
Write-Host "================================================================================" -ForegroundColor Cyan

# 1. Cleanup stale processes
Write-Host "[*] Cleaning up stale background processes..." -ForegroundColor Yellow
powershell -NoProfile -ExecutionPolicy Bypass -File "$ScriptDir\cleanup.ps1"

$FailedSuites = @()

# 2. Suite 1: v0.2 Regression Acceptance Suite
Write-Host "`n>>> RUNNING SUITE 1: v0.2 Regression Acceptance Tests (Rust + Live OpenSSH)..." -ForegroundColor Magenta
try {
    powershell -NoProfile -ExecutionPolicy Bypass -File "$ScriptDir\test-v02.ps1"
    Write-Host "[PASS] Suite 1: v0.2 Regressions Passed!" -ForegroundColor Green
} catch {
    Write-Host "[-] Suite 1 FAILED: $_" -ForegroundColor Red
    $FailedSuites += "Suite 1: v0.2 Regressions"
}

# 3. Suite 2: Client Contract & Protocol Framing Tests
Write-Host "`n>>> RUNNING SUITE 2: Client Contract & Wire Protocol Acceptance Tests..." -ForegroundColor Magenta
try {
    python "$BaseDir\tests\client-contract\test_contract.py"
    if ($LASTEXITCODE -ne 0) { throw "Exit code $LASTEXITCODE" }
    Write-Host "[PASS] Suite 2: Client Contract Tests Passed!" -ForegroundColor Green
} catch {
    Write-Host "[-] Suite 2 FAILED: $_" -ForegroundColor Red
    $FailedSuites += "Suite 2: Client Contract"
}

# 4. Suite 3: Phase B VM-Hosted web2 SvelteKit Live SSH Verification
Write-Host "`n>>> RUNNING SUITE 3: VM-Hosted web2 Live OpenSSH Verification..." -ForegroundColor Magenta
try {
    python "$ScriptDir\verify-v03-web2-live.py"
    if ($LASTEXITCODE -ne 0) { throw "Exit code $LASTEXITCODE" }
    Write-Host "[PASS] Suite 3: VM-Hosted web2 Live Verification Passed!" -ForegroundColor Green
} catch {
    Write-Host "[-] Suite 3 FAILED: $_" -ForegroundColor Red
    $FailedSuites += "Suite 3: VM-Hosted web2 Live SSH"
}

# 5. Suite 4: Phase F Simulated ESP32 Embedded Bridge Live SSH Verification
Write-Host "`n>>> RUNNING SUITE 4: Simulated ESP32 Embedded Bridge Live OpenSSH Verification..." -ForegroundColor Magenta
try {
    python "$ScriptDir\verify-v03-esp32-live.py"
    if ($LASTEXITCODE -ne 0) { throw "Exit code $LASTEXITCODE" }
    Write-Host "[PASS] Suite 4: Simulated ESP32 Live Verification Passed!" -ForegroundColor Green
} catch {
    Write-Host "[-] Suite 4 FAILED: $_" -ForegroundColor Red
    $FailedSuites += "Suite 4: Simulated ESP32 Live SSH"
}

# Cleanup
powershell -NoProfile -ExecutionPolicy Bypass -File "$ScriptDir\cleanup.ps1"

Write-Host "`n================================================================================" -ForegroundColor Cyan
Write-Host "   MASTER TEST SUMMARY" -ForegroundColor Cyan
Write-Host "================================================================================" -ForegroundColor Cyan

if ($FailedSuites.Count -eq 0) {
    Write-Host "[+] ALL v0.3 ACCEPTANCE TEST SUITES PASSED (100% GREEN)!" -ForegroundColor Green
    Write-Host "    - Zero v0.2 regressions" -ForegroundColor Green
    Write-Host "    - Client contract schemas and limits validated" -ForegroundColor Green
    Write-Host "    - VM-hosted apps/web2 live SSH verified" -ForegroundColor Green
    Write-Host "    - Simulated ESP32 SPIFFS hosting & bridge live SSH verified" -ForegroundColor Green
    exit 0
} else {
    Write-Host "[-] THE FOLLOWING SUITES FAILED:" -ForegroundColor Red
    foreach ($f in $FailedSuites) {
        Write-Host "    - $f" -ForegroundColor Red
    }
    exit 1
}
