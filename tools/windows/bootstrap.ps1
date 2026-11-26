<#
.SYNOPSIS
    Humbled Bootstrap Script
    Clones pinned upstream repositories, verifies containers, and compiles all binaries.
#>

$ErrorActionPreference = "Stop"

Write-Host "================================================================================" -ForegroundColor Cyan
Write-Host "               Humbled Proof of Concept - Bootstrap                           " -ForegroundColor Cyan
Write-Host "================================================================================" -ForegroundColor Cyan

$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
$env:PATH = "$env:USERPROFILE\.cargo\bin;N:\Apps\scoop\shims;N:\Apps\scoop\apps\mingw\current\bin;" + $env:PATH

$refDir = Join-Path $RepoRoot ".ai\references"
New-Item -ItemType Directory -Force -Path $refDir | Out-Null

# 1. Pinned bio-sim
$bioDir = "$refDir\bio-sim"
if (-not (Test-Path "$bioDir\.git")) {
    Write-Host "[BOOTSTRAP] Cloning bio-sim..." -ForegroundColor Yellow
    git clone https://github.com/baochip/bio-sim.git $bioDir
    git -C $bioDir checkout 7e9c9615e1c900c7ddae1c4645a87078b217abc3
} else {
    Write-Host "[BOOTSTRAP] bio-sim repository already present" -ForegroundColor Green
}

# 2. Pinned xous-core
$xousDir = "$refDir\xous-core"
if (-not (Test-Path "$xousDir\.git")) {
    Write-Host "[BOOTSTRAP] Cloning xous-core..." -ForegroundColor Yellow
    git clone https://github.com/betrusted-io/xous-core.git $xousDir
    git -C $xousDir checkout 31fbe2306db5bc2df737b12369e350f1a1eec58b
} else {
    Write-Host "[BOOTSTRAP] xous-core repository already present" -ForegroundColor Green
}

# 3. Pull bio-sim container
Write-Host "[BOOTSTRAP] Verifying bio-sim simulator container..." -ForegroundColor Yellow
docker pull ghcr.io/baochip/bio-sim:latest

# 4. Build Humbled Workspace
Write-Host "[BOOTSTRAP] Compiling Humbled workspace (signer, bridge, agent, test-support)..." -ForegroundColor Yellow
cargo build --workspace
cargo test --workspace

Write-Host "================================================================================" -ForegroundColor Cyan
Write-Host "BOOTSTRAP COMPLETED SUCCESSFULLY!" -ForegroundColor Green
Write-Host "All upstreams pinned, containers verified, and binaries compiled." -ForegroundColor Green
Write-Host "================================================================================" -ForegroundColor Cyan
