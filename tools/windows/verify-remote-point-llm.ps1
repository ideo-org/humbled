<#
.SYNOPSIS
    Verify End-to-End SSH Authentication against Remote Linux VM (point-llm)
    using the Primary Microkernel Key loaded from uncommitted .env.
#>

$ErrorActionPreference = "Continue"

Write-Host "================================================================================" -ForegroundColor Cyan
Write-Host "     Humbled Live Remote E2E: Real point-llm Linux Host Authentication         " -ForegroundColor Cyan
Write-Host "================================================================================" -ForegroundColor Cyan

# 1. Start Humbled in Primary mode (using .env uncommitted seed)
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

# 3. Test Real SSH Login with IdentitiesOnly=yes using the Primary public key against remote host point-llm
Write-Host "`n[STEP 3] Authenticating with Remote Linux Host (point-llm / 34.11.170.5)..." -ForegroundColor Yellow
$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
$primaryPub = Join-Path $env:USERPROFILE ".humbled\keys\demo.pub"
if (-not (Test-Path $primaryPub)) {
    $primaryPub = Join-Path $RepoRoot ".ai\demo.pub"
}
$sshOut = & "C:\Windows\System32\OpenSSH\ssh.exe" -i $primaryPub -o IdentitiesOnly=yes -o StrictHostKeyChecking=no -o PasswordAuthentication=no -o PubkeyAuthentication=yes -o BatchMode=yes humbled-test@34.11.170.5 "echo REMOTE_PRIMARY_CHIP_AUTH_VERIFIED && whoami && id && (sudo -n true 2>&1 || echo 'CONFIRMED: sudo rejected (non-privileged user)')" 2>&1
Write-Host "$sshOut"

$authSucceeded = ($sshOut -match "REMOTE_PRIMARY_CHIP_AUTH_VERIFIED") -and ($sshOut -match "uid=1029\(humbled-test\)")
if ($authSucceeded) {
    Write-Host "`n[PASS] REMOTE SSH AUTHENTICATION SUCCEEDED TO POINT-LLM VIA PRIMARY CHIP KEY (.env)!" -ForegroundColor Green
} else {
    Write-Host "`n[FAIL] Remote SSH Authentication failed!" -ForegroundColor Red
}

# 4. Clean up
& .\tools\windows\cleanup.ps1

if ($authSucceeded) {
    exit 0
} else {
    exit 1
}
