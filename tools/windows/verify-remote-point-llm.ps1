<#
.SYNOPSIS
    Verify End-to-End SSH Authentication against Remote Linux VM (point-llm)
    using the hardcoded Dabao static test key held inside the Humbled microkernel signer.
#>

$ErrorActionPreference = "Continue"

Write-Host "================================================================================" -ForegroundColor Cyan
Write-Host "     Humbled Live Remote E2E: Real point-llm Linux Host Authentication         " -ForegroundColor Cyan
Write-Host "================================================================================" -ForegroundColor Cyan

# 1. Start Humbled in Dabao Static mode
Write-Host "`n[STEP 1] Starting Humbled with Hardcoded Dabao Static Key..." -ForegroundColor Yellow
& .\tools\windows\start-humbled.ps1 -Dabao
Start-Sleep -Seconds 2

$env:SSH_AUTH_SOCK = "\\.\pipe\humbled-ssh-agent"

# 2. Query Agent via ssh-add
Write-Host "`n[STEP 2] Querying OpenSSH Agent for Loaded Identities..." -ForegroundColor Yellow
$agentList = & "C:\Windows\System32\OpenSSH\ssh-add.exe" -l 2>&1
Write-Host "$agentList"

if ($agentList -notmatch "SHA256:bT5\+L9uKbDUZSYOoTt3wubfeQz4eGfqPY9xFnClUu5U") {
    Write-Host "[FAIL] Dabao static key not found in agent!" -ForegroundColor Red
    & .\tools\windows\cleanup.ps1
    exit 1
}
Write-Host "[PASS] Dabao static key successfully loaded in agent!" -ForegroundColor Green

# 3. Test Real SSH Login with IdentitiesOnly=yes using the Dabao public key against remote host point-llm
Write-Host "`n[STEP 3] Authenticating with Remote Linux Host (point-llm / 34.11.170.5)..." -ForegroundColor Yellow
$dabaoPub = "N:\hack\humbled\.ai\dabao_test.pub"
$sshOut = & "C:\Windows\System32\OpenSSH\ssh.exe" -i $dabaoPub -o IdentitiesOnly=yes -o StrictHostKeyChecking=no -o PasswordAuthentication=no -o PubkeyAuthentication=yes -o BatchMode=yes humbled-test@34.11.170.5 "echo REMOTE_DABAO_CHIP_AUTH_VERIFIED && whoami && id && (sudo -n true 2>&1 || echo 'CONFIRMED: sudo rejected (non-privileged user)')" 2>&1
Write-Host "$sshOut"

$authSucceeded = ($sshOut -match "REMOTE_DABAO_CHIP_AUTH_VERIFIED") -and ($sshOut -match "uid=1029\(humbled-test\)")
if ($authSucceeded) {
    Write-Host "`n[PASS] REMOTE SSH AUTHENTICATION SUCCEEDED TO POINT-LLM VIA DABAO CHIP KEY!" -ForegroundColor Green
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
