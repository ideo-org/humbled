<#
.SYNOPSIS
    Humbled Phase 2 & 3 - Xous Hosted Signer and Bridge Verification Script
#>

$ErrorActionPreference = "Stop"

Write-Host "================================================================================" -ForegroundColor Cyan
Write-Host "               Humbled Phase 2 & 3 - Xous Hosted Verification                 " -ForegroundColor Cyan
Write-Host "================================================================================" -ForegroundColor Cyan

$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
$env:PATH = "$env:USERPROFILE\.cargo\bin;N:\Apps\scoop\shims;N:\Apps\scoop\apps\mingw\current\bin;" + $env:PATH

$signerBin = Join-Path $RepoRoot "target\debug\humbled-signer.exe"
$bridgeBin = Join-Path $RepoRoot "target\debug\humbled-xous-bridge.exe"

if (-not (Test-Path $signerBin) -or -not (Test-Path $bridgeBin)) {
    Write-Host "[BUILD] Compiling binaries..." -ForegroundColor Yellow
    cargo build --bin humbled-signer --bin humbled-xous-bridge
}

$port = 44555
Write-Host "[TEST-XOUS] Starting hosted Humbled signer service on 127.0.0.1:$port..." -ForegroundColor Yellow
$signerProc = Start-Process -FilePath $signerBin -ArgumentList "--listen", "127.0.0.1:$port", "--comment", "xous-test@humbled", "--unprotected-v01-bypass" -PassThru
Start-Sleep -Milliseconds 800

try {
    # 1. Ping / Request-Reply Test
    Write-Host "`n[TEST 1] Ping Request / Reply Verification..." -ForegroundColor Yellow
    $pingOut = & $bridgeBin --ping --target 127.0.0.1:$port 2>&1
    Write-Host "$pingOut"
    if ($LASTEXITCODE -ne 0) { throw "Ping test failed!" }

    # 2. Service Metadata & Capabilities Query
    Write-Host "`n[TEST 2] Service Information & Capabilities Query..." -ForegroundColor Yellow
    $infoOut = & $bridgeBin --info --target 127.0.0.1:$port 2>&1
    Write-Host "$infoOut"
    if ($LASTEXITCODE -ne 0) { throw "Info query failed!" }

    # 3. Cryptographic Signing & Independent Verification
    Write-Host "`n[TEST 3] Ed25519 Signing & Independent Verification..." -ForegroundColor Yellow
    $signOut = & $bridgeBin --test-sign --target 127.0.0.1:$port 2>&1
    Write-Host "$signOut"
    if ($LASTEXITCODE -ne 0) { throw "Signing test failed!" }

    Write-Host "`n================================================================================" -ForegroundColor Cyan
    Write-Host "PHASE 2 & 3 HOSTED XOUS SIGNER & BRIDGE VERIFICATION PASSED!" -ForegroundColor Green
    Write-Host "================================================================================" -ForegroundColor Cyan
} finally {
    Write-Host "[CLEANUP] Stopping hosted signer service..."
    Stop-Process -Id $signerProc.Id -Force -ErrorAction SilentlyContinue
}
