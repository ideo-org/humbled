<#
.SYNOPSIS
    Verify End-to-End SSH Authentication against Host OS OpenSSH Server
    using the Primary Microkernel Key loaded from uncommitted .env.
#>

$ErrorActionPreference = "Continue"

Write-Host "================================================================================" -ForegroundColor Cyan
Write-Host "       Humbled Live E2E: Real Windows OpenSSH Server Authentication            " -ForegroundColor Cyan
Write-Host "================================================================================" -ForegroundColor Cyan

# 1. Start Humbled in Primary mode (using uncommitted .env seed)
Write-Host "`n[STEP 1] Starting Humbled with Primary Microkernel Key (.env)..." -ForegroundColor Yellow
& .\tools\windows\start-humbled.ps1 -Primary -Bypass
Start-Sleep -Seconds 2

$env:SSH_AUTH_SOCK = "\\.\pipe\humbled-ssh-agent"

# 2. Query Agent via ssh-add
Write-Host "`n[STEP 2] Querying OpenSSH Agent for Loaded Identities..." -ForegroundColor Yellow
$agentList = & "C:\Windows\System32\OpenSSH\ssh-add.exe" -l 2>&1
Write-Host "$agentList"

$primaryFp = "SHA256:AEvpTRYMkCjEJMJmcfZQYeBp8/jfSp33lrr7thwimOo"
if ($agentList -notmatch [regex]::Escape($primaryFp)) {
    Write-Host "[FAIL] Primary key ($primaryFp) not found in agent!" -ForegroundColor Red
    & .\tools\windows\cleanup.ps1
    exit 1
}
Write-Host "[PASS] Primary key ($primaryFp) successfully loaded in agent!" -ForegroundColor Green

# 3. Test Real SSH Login with IdentitiesOnly=yes using the Primary public key
Write-Host "`n[STEP 3] Authenticating with Local Windows OpenSSH Server (port 22)..." -ForegroundColor Yellow
$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
$primaryPub = Join-Path $env:USERPROFILE ".humbled\keys\demo.pub"
if (-not (Test-Path $primaryPub)) {
    $primaryPub = Join-Path $RepoRoot ".ai\demo.pub"
}
$sshOut = & "C:\Windows\System32\OpenSSH\ssh.exe" -i $primaryPub -o IdentitiesOnly=yes -o StrictHostKeyChecking=no -o PasswordAuthentication=no -o PubkeyAuthentication=yes -o BatchMode=yes -v "$env:USERNAME@127.0.0.1" "echo PRIMARY_CHIP_AUTH_VERIFIED && whoami" 2>&1
Write-Host "$sshOut"

$authSucceeded = ($sshOut -match "PRIMARY_CHIP_AUTH_VERIFIED") -and (($sshOut -match "Authenticated to") -or ($sshOut -match "Authentication succeeded"))
if ($authSucceeded) {
    Write-Host "`n[PASS] REAL SSH AUTHENTICATION SUCCEEDED VIA PRIMARY CHIP KEY (.env)!" -ForegroundColor Green
} else {
    Write-Host "`n[FAIL] SSH Authentication failed!" -ForegroundColor Red
}

# 4. Clean up
& .\tools\windows\cleanup.ps1

if ($authSucceeded) {
    exit 0
} else {
    exit 1
}
