<#
.SYNOPSIS
    Verify End-to-End SSH Authentication against Host OS OpenSSH Server
    using the hardcoded Dabao static test key held inside the Humbled microkernel signer.
#>

$ErrorActionPreference = "Continue"

Write-Host "================================================================================" -ForegroundColor Cyan
Write-Host "       Humbled Live E2E: Real Windows OpenSSH Server Authentication            " -ForegroundColor Cyan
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

# 3. Test Real SSH Login with IdentitiesOnly=yes using the Dabao public key
Write-Host "`n[STEP 3] Authenticating with Local Windows OpenSSH Server (port 22)..." -ForegroundColor Yellow
$dabaoPub = "N:\hack\humbled\.ai\dabao_test.pub"
$sshOut = & "C:\Windows\System32\OpenSSH\ssh.exe" -i $dabaoPub -o IdentitiesOnly=yes -o StrictHostKeyChecking=no -o PasswordAuthentication=no -o PubkeyAuthentication=yes -o BatchMode=yes -v hiro@127.0.0.1 "echo DABAO_CHIP_AUTH_VERIFIED && whoami" 2>&1
Write-Host "$sshOut"

$authSucceeded = ($sshOut -match "DABAO_CHIP_AUTH_VERIFIED") -and (($sshOut -match "Authenticated to") -or ($sshOut -match "Authentication succeeded"))
if ($authSucceeded) {
    Write-Host "`n[PASS] REAL SSH AUTHENTICATION SUCCEEDED VIA DABAO HARDCODED CHIP KEY!" -ForegroundColor Green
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
