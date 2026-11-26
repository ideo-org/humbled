<#
.SYNOPSIS
    Humbled Phase 5 - End-to-End SSH Authentication Verification Script
    Executes real SSH logins with Windows OpenSSH client against live SSH test server:
    - Test 1: Successful login with key generated and held inside hosted signer
    - Test 2: Negative test - Signer stopped (must fail, no password fallback)
    - Test 3: Negative test - Wrong key in authorized_keys (must fail, no password fallback)
#>

$ErrorActionPreference = "Continue"

Write-Host "================================================================================" -ForegroundColor Cyan
Write-Host "         Humbled Phase 5 - End-to-End SSH Authentication Verification          " -ForegroundColor Cyan
Write-Host "================================================================================" -ForegroundColor Cyan

$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
$env:PATH = "$env:USERPROFILE\.cargo\bin;N:\Apps\scoop\shims;N:\Apps\scoop\apps\mingw\current\bin;" + $env:PATH

$expDir = Join-Path $RepoRoot ".ai\experiments\ssh_e2e"
New-Item -ItemType Directory -Force -Path $expDir | Out-Null

$signerBin = Join-Path $RepoRoot "target\debug\humbled-signer.exe"
$bridgeBin = Join-Path $RepoRoot "target\debug\humbled-xous-bridge.exe"
$agentBin = Join-Path $RepoRoot "target\debug\humbled-agent.exe"
$sshdScript = Join-Path $RepoRoot "tools\ssh\test_sshd.py"

$uvBin = "uv"
if (Test-Path "N:\Apps\scoop\shims\uv.exe") {
    $uvBin = "N:\Apps\scoop\shims\uv.exe"
} elseif (Test-Path "C:\Users\hiro\scoop\shims\uv.exe") {
    $uvBin = "C:\Users\hiro\scoop\shims\uv.exe"
}

$signerPort = 44558
$sshPort = 22226
$pipeName = "\\.\pipe\humbled-ssh-e2e-suite"

function Wait-PortListening($port, $maxWaitSec = 10) {
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    while ($sw.Elapsed.TotalSeconds -lt $maxWaitSec) {
        try {
            $client = [System.Net.Sockets.TcpClient]::new()
            $iar = $client.BeginConnect("127.0.0.1", $port, $null, $null)
            if ($iar.AsyncWaitHandle.WaitOne(300, $false)) {
                $client.EndConnect($iar)
                $client.Close()
                return $true
            }
            $client.Close()
        } catch {}
        Start-Sleep -Milliseconds 200
    }
    return $false
}

# Clean any leftover processes
Get-Process -Name "humbled-signer", "humbled-agent" -ErrorAction SilentlyContinue | Stop-Process -Force

# -----------------------------------------------------------------------------
# TEST 1: Real SSH Authentication Success
# -----------------------------------------------------------------------------
Write-Host "`n[PHASE 5 - TEST 1] Starting Hosted Signer + SSH Agent Adapter..." -ForegroundColor Yellow
$signerProc1 = Start-Process -FilePath $signerBin -ArgumentList "--listen", "127.0.0.1:$signerPort", "--comment", "e2e-user@humbled", "--unprotected-v01-bypass" -PassThru
if (-not (Wait-PortListening $signerPort 10)) {
    Write-Host "[FAIL] Timed out waiting for signer to bind to port $signerPort" -ForegroundColor Red
    exit 1
}

# Retrieve active public key authorized_keys entry
$infoOut = & $bridgeBin --info --target 127.0.0.1:$signerPort 2>&1
$authLine = ($infoOut | Select-String "ssh-ed25519 AAA").ToString().Trim()
Set-Content -Path "$expDir\authorized_keys" -Value $authLine

Write-Host "[PHASE 5 - TEST 1] Generated Ephemeral Public Key:"
Write-Host "                   $authLine"

# Start agent
$agentProc = Start-Process -FilePath $agentBin -ArgumentList "--signer", "127.0.0.1:$signerPort", "--pipe", $pipeName, "--unprotected-v01-bypass" -PassThru
Start-Sleep -Milliseconds 1000

# Start test SSH server with matching authorized_keys
Write-Host "[PHASE 5 - TEST 1] Launching test SSH server on port $sshPort..." -ForegroundColor Yellow
$sshdProc = Start-Process -FilePath $uvBin -ArgumentList "run", "--with", "asyncssh", "--with", "cryptography", "python", $sshdScript, "--port", "$sshPort", "--authorized-keys", "$expDir\authorized_keys" -PassThru
if (-not (Wait-PortListening $sshPort 15)) {
    Write-Host "[WARN] Timed out waiting for test SSH server to bind to port $sshPort" -ForegroundColor Yellow
}

$env:SSH_AUTH_SOCK = $pipeName

Write-Host "[PHASE 5 - TEST 1] Executing OpenSSH client authentication..." -ForegroundColor Yellow
$sshSuccessOut = & "C:\Windows\System32\OpenSSH\ssh.exe" -p $sshPort -o ConnectTimeout=5 -o StrictHostKeyChecking=no -o UserKnownHostsFile=NUL -o PasswordAuthentication=no -o PubkeyAuthentication=yes -o BatchMode=yes testuser@127.0.0.1 test 2>&1
Write-Host "$sshSuccessOut"

$test1Passed = ($sshSuccessOut -match "HUMBLED_SSH_AUTH_SUCCESS")
if ($test1Passed) {
    Write-Host "[PASS] TEST 1 SUCCEEDED: Real SSH authentication succeeded via hosted Xous signer!" -ForegroundColor Green
} else {
    Write-Host "[FAIL] TEST 1 FAILED: Could not authenticate via hosted signer!" -ForegroundColor Red
}

# -----------------------------------------------------------------------------
# TEST 2: Signer Stopped Failure Test
# -----------------------------------------------------------------------------
Write-Host "`n[PHASE 5 - TEST 2] Stopping hosted signer service (Negative Test)..." -ForegroundColor Yellow
Stop-Process -Id $signerProc1.Id -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 600

Write-Host "[PHASE 5 - TEST 2] Attempting SSH authentication while signer is down..." -ForegroundColor Yellow
$sshDownOut = & "C:\Windows\System32\OpenSSH\ssh.exe" -p $sshPort -o StrictHostKeyChecking=no -o UserKnownHostsFile=NUL -o PasswordAuthentication=no -o PubkeyAuthentication=yes -o BatchMode=yes -o ConnectTimeout=3 testuser@127.0.0.1 test 2>&1
Write-Host "$sshDownOut"

$test2Passed = ($sshDownOut -match "Permission denied") -and ($sshDownOut -notmatch "HUMBLED_SSH_AUTH_SUCCESS")
if ($test2Passed) {
    Write-Host "[PASS] TEST 2 SUCCEEDED: Authentication correctly rejected when signer is stopped (No password fallback)!" -ForegroundColor Green
} else {
    Write-Host "[FAIL] TEST 2 FAILED: Unexpected behavior when signer is stopped!" -ForegroundColor Red
}

# -----------------------------------------------------------------------------
# TEST 3: Wrong Key Failure Test
# -----------------------------------------------------------------------------
Write-Host "`n[PHASE 5 - TEST 3] Restarting signer and configuring DIFFERENT valid key in authorized_keys (Negative Test)..." -ForegroundColor Yellow
$signerProc2 = Start-Process -FilePath $signerBin -ArgumentList "--listen", "127.0.0.1:$signerPort", "--comment", "e2e-user@humbled", "--unprotected-v01-bypass" -PassThru
Wait-PortListening $signerPort 10 | Out-Null

# Generate a legitimate but different Ed25519 key to test wrong-key rejection
$otherKeyPath = "$expDir\unauthorized_id_ed25519"
if (Test-Path $otherKeyPath) { Remove-Item -Force "$otherKeyPath*" }
& "C:\Windows\System32\OpenSSH\ssh-keygen.exe" -t ed25519 -f $otherKeyPath -N '""' -C "different-user@other" -q
$differentAuthLine = (Get-Content "$otherKeyPath.pub").Trim()
Set-Content -Path "$expDir\authorized_keys_wrong" -Value $differentAuthLine

Write-Host "[PHASE 5 - TEST 3] Launching test SSH server configured with different authorized key..." -ForegroundColor Yellow
$sshPort3 = 22227
$sshdProc3 = Start-Process -FilePath $uvBin -ArgumentList "run", "--with", "asyncssh", "--with", "cryptography", "python", $sshdScript, "--port", "$sshPort3", "--authorized-keys", "$expDir\authorized_keys_wrong" -PassThru
if (-not (Wait-PortListening $sshPort3)) {
    Write-Host "[WARN] Timed out waiting for test SSH server to bind to port $sshPort3" -ForegroundColor Yellow
}

Write-Host "[PHASE 5 - TEST 3] Attempting SSH authentication with mismatched key..." -ForegroundColor Yellow
$sshWrongKeyOut = & "C:\Windows\System32\OpenSSH\ssh.exe" -p $sshPort3 -o StrictHostKeyChecking=no -o UserKnownHostsFile=NUL -o PasswordAuthentication=no -o PubkeyAuthentication=yes -o BatchMode=yes -o ConnectTimeout=3 testuser@127.0.0.1 test 2>&1
Write-Host "$sshWrongKeyOut"

Stop-Process -Id $sshdProc3.Id -Force -ErrorAction SilentlyContinue

$test3Passed = ($sshWrongKeyOut -match "Permission denied") -and ($sshWrongKeyOut -notmatch "HUMBLED_SSH_AUTH_SUCCESS")
if ($test3Passed) {
    Write-Host "[PASS] TEST 3 SUCCEEDED: Authentication correctly rejected for wrong key (No password fallback)!" -ForegroundColor Green
} else {
    Write-Host "[FAIL] TEST 3 FAILED: Unexpected behavior with wrong key!" -ForegroundColor Red
}

# -----------------------------------------------------------------------------
# Clean up
# -----------------------------------------------------------------------------
Stop-Process -Id $sshdProc.Id -Force -ErrorAction SilentlyContinue
Stop-Process -Id $agentProc.Id -Force -ErrorAction SilentlyContinue
Stop-Process -Id $signerProc2.Id -Force -ErrorAction SilentlyContinue

Write-Host "`n================================================================================" -ForegroundColor Cyan
Write-Host "PHASE 5 END-TO-END TEST SUMMARY:" -ForegroundColor Cyan
Write-Host "  Test 1 (Success Authentication): $(if ($test1Passed) {'PASS'} else {'FAIL'})" -ForegroundColor $(if ($test1Passed) {'Green'} else {'Red'})
Write-Host "  Test 2 (Signer Stopped Failure): $(if ($test2Passed) {'PASS'} else {'FAIL'})" -ForegroundColor $(if ($test2Passed) {'Green'} else {'Red'})
Write-Host "  Test 3 (Wrong Key Failure):      $(if ($test3Passed) {'PASS'} else {'FAIL'})" -ForegroundColor $(if ($test3Passed) {'Green'} else {'Red'})
Write-Host "================================================================================" -ForegroundColor Cyan

if ($test1Passed -and $test2Passed -and $test3Passed) {
    Write-Host "ALL PHASE 5 TESTS PASSED SUCCESSFULLY!" -ForegroundColor Green
    exit 0
} else {
    Write-Host "SOME PHASE 5 TESTS FAILED!" -ForegroundColor Red
    exit 1
}
