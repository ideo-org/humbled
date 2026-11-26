<#
.SYNOPSIS
    Starts the full hosted Humbled v0.2 stack:
    - Signer Service (with visual challenge authorization)
    - Visual Authorization Local Web Server (loopback http://127.0.0.1:9999)
    - SSH Agent Adapter (Named Pipe \\.\pipe\humbled-ssh-agent)
#>

param(
    [switch]$Primary,
    [switch]$Dabao,
    [switch]$Existing,
    [string]$KeyFile = "",
    [string]$Comment = "humbled-hosted@xous",
    [string]$PipeName = "\\.\pipe\humbled-ssh-agent",
    [int]$SignerPort = 44555,
    [int]$WebPort = 9999,
    [string]$SecretChar = "1",
    [string]$Client = "web2",
    [switch]$Bypass
)

$ErrorActionPreference = "Stop"

$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
$env:PATH = "$env:USERPROFILE\.cargo\bin;N:\Apps\scoop\shims;N:\Apps\scoop\apps\mingw\current\bin;" + $env:PATH

$signerBin = Join-Path $RepoRoot "target\debug\humbled-signer.exe"
$bridgeBin = Join-Path $RepoRoot "target\debug\humbled-xous-bridge.exe"
$agentBin = Join-Path $RepoRoot "target\debug\humbled-agent.exe"
$webScript = Join-Path $RepoRoot "apps\web\server.py"

# Stop any existing instances
& (Join-Path $PSScriptRoot "cleanup.ps1") | Out-Null

Write-Host "================================================================================" -ForegroundColor Cyan
Write-Host "HUMBLED v0.2 — VISUAL CHALLENGE-GATED SIGNING" -ForegroundColor Yellow
Write-Host "Your laptop can ask. The chip decides." -ForegroundColor Yellow
Write-Host "================================================================================" -ForegroundColor Cyan
Write-Host "Starting Humbled Hosted Signer Service on 127.0.0.1:$SignerPort..." -ForegroundColor Yellow

$signerArgs = @("--listen", "127.0.0.1:$SignerPort", "--secret-char", $SecretChar)
if ($Primary) {
    $signerArgs += "--primary"
    Write-Host "Identity Mode: PRIMARY MICROKERNEL IDENTITY (.env / environment)" -ForegroundColor Green
} elseif ($Dabao) {
    $signerArgs += "--dabao"
    Write-Host "Identity Mode: HARDCODED DABAO STATIC KEY (constant seed for testing)" -ForegroundColor Green
} elseif ($Existing) {
    $signerArgs += "--existing"
    Write-Host "Identity Mode: EXISTING USER KEY (~/.ssh/id_ed25519)" -ForegroundColor Green
} elseif ($KeyFile -ne "") {
    $signerArgs += @("--key-file", $KeyFile)
    Write-Host "Identity Mode: CUSTOM KEY FILE ($KeyFile)" -ForegroundColor Green
} else {
    $signerArgs += @("--comment", $Comment)
    Write-Host "Identity Mode: EPHEMERAL IDENTITY ($Comment)" -ForegroundColor Green
}

if ($Bypass) {
    $signerArgs += "--unprotected-v01-bypass"
    Write-Host "Authorization Mode: [WARN] UNPROTECTED V0.1 BYPASS ACTIVE!" -ForegroundColor Red
} else {
    Write-Host "Authorization Mode: VISUAL CHALLENGE REQUIRED (Secret Char: '$SecretChar')" -ForegroundColor Green
}

$signerProc = Start-Process -FilePath $signerBin -ArgumentList $signerArgs -NoNewWindow -PassThru
Start-Sleep -Milliseconds 800

# Ensure web2 build exists if using web2
$web2Dir = Join-Path $RepoRoot "apps\web2"
if ($Client -eq "web2" -and -not (Test-Path (Join-Path $web2Dir "build\index.html"))) {
    Write-Host "Building apps/web2 SvelteKit static client..." -ForegroundColor Yellow
    Push-Location $web2Dir
    bun run build
    Pop-Location
}

# Start Web UI Server
Write-Host "Starting Humbled Visual Authorization Web Server ($Client) on http://127.0.0.1:$WebPort/..." -ForegroundColor Yellow
$webProc = Start-Process -FilePath "python" -ArgumentList $webScript, "--port", "$WebPort", "--signer", "127.0.0.1:$SignerPort", "--client", $Client -NoNewWindow -PassThru
Start-Sleep -Milliseconds 800

# Automatically open WebApp in default browser
try {
    Start-Process "http://127.0.0.1:$WebPort/"
    Write-Host "[INFO] Opened Humbled Web UI in default browser: http://127.0.0.1:$WebPort/" -ForegroundColor Green
} catch {
    Write-Host "[WARN] Could not automatically launch default browser: $_" -ForegroundColor Yellow
}

Write-Host "Starting Humbled SSH-Agent Adapter on $PipeName..." -ForegroundColor Yellow
$agentArgs = @("--signer", "127.0.0.1:$SignerPort", "--pipe", $PipeName, "--web-ui", "http://127.0.0.1:$WebPort")
if ($Bypass) {
    $agentArgs += "--unprotected-v01-bypass"
}

$agentProc = Start-Process -FilePath $agentBin -ArgumentList $agentArgs -NoNewWindow -PassThru
Start-Sleep -Milliseconds 800

# Retrieve active public key
$infoOut = & $bridgeBin --info --target 127.0.0.1:$SignerPort 2>&1
$authLine = ($infoOut | Select-String "ssh-ed25519 AAA").ToString().Trim()
$fpLine = ($infoOut | Select-String "SHA256:").ToString().Trim()

# Save state
$stateDir = Join-Path $RepoRoot ".ai"
New-Item -ItemType Directory -Force -Path $stateDir | Out-Null
$state = [PSCustomObject]@{
    SignerPid = $signerProc.Id
    WebPid = $webProc.Id
    AgentPid = $agentProc.Id
    PipeName = $PipeName
    SignerPort = $SignerPort
    WebPort = $WebPort
    Client = $Client
    SecretChar = $SecretChar
    Bypass = $Bypass.IsPresent
    AuthorizedKeysLine = $authLine
    Fingerprint = $fpLine
    StartedAt = (Get-Date).ToString("o")
}
$state | ConvertTo-Json | Set-Content -Path "$stateDir\humbled_running_state.json"

Write-Host "`n[SUCCESS] Humbled v0.3 stack is active with $Client Web UI!" -ForegroundColor Green
Write-Host "Signer PID: $($signerProc.Id) (tcp://127.0.0.1:$SignerPort)"
Write-Host "Web UI PID: $($webProc.Id) (http://127.0.0.1:$WebPort/)"
Write-Host "Agent PID:  $($agentProc.Id) (pipe: $PipeName)"
Write-Host "Active Fingerprint: $fpLine"
Write-Host "Configured Secret Character: '$SecretChar'"
Write-Host "`nAuthorized Keys Entry:" -ForegroundColor Cyan
Write-Host "$authLine" -ForegroundColor White
Write-Host "`nTo use with Windows OpenSSH client, run in your shell:" -ForegroundColor Yellow
Write-Host "`$env:SSH_AUTH_SOCK = `"$PipeName`"" -ForegroundColor White
Write-Host "ssh-add.exe -l" -ForegroundColor White
Write-Host "ssh user@host (Browser will open challenge automatically!)" -ForegroundColor White
Write-Host "`nTo stop the stack, run: .\tools\windows\cleanup.ps1" -ForegroundColor Gray
Write-Host "================================================================================" -ForegroundColor Cyan
