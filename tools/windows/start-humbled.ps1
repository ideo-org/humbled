<#
.SYNOPSIS
    Starts the full hosted Humbled stack (Signer Service + SSH Agent Adapter).
#>

param(
    [switch]$Dabao,
    [switch]$Existing,
    [string]$KeyFile = "",
    [string]$Comment = "humbled-hosted@xous",
    [string]$PipeName = "\\.\pipe\humbled-ssh-agent",
    [int]$SignerPort = 44555
)

$ErrorActionPreference = "Stop"

$env:PATH = "N:\Apps\scoop\shims;N:\Apps\scoop\apps\mingw\current\bin;C:\Users\hiro\.cargo\bin;" + $env:PATH

$signerBin = "N:\hack\humbled\target\debug\humbled-signer.exe"
$bridgeBin = "N:\hack\humbled\target\debug\humbled-xous-bridge.exe"
$agentBin = "N:\hack\humbled\target\debug\humbled-agent.exe"

# Stop any existing instances
Get-Process -Name "humbled-signer", "humbled-agent" -ErrorAction SilentlyContinue | Stop-Process -Force

Write-Host "================================================================================" -ForegroundColor Cyan
Write-Host "DEVELOPMENT MODE — AUTOMATIC SIGNING — EPHEMERAL TEST IDENTITY" -ForegroundColor Yellow
Write-Host "Your laptop can ask. The chip decides." -ForegroundColor Yellow
Write-Host "================================================================================" -ForegroundColor Cyan
Write-Host "Starting Humbled Hosted Signer Service on 127.0.0.1:$SignerPort..." -ForegroundColor Yellow

$signerArgs = @("--listen", "127.0.0.1:$SignerPort")
if ($Dabao) {
    $signerArgs += "--dabao"
    Write-Host "Mode: HARDCODED DABAO STATIC KEY (constant seed for testing)" -ForegroundColor Green
} elseif ($Existing) {
    $signerArgs += "--existing"
    Write-Host "Mode: EXISTING USER KEY (~/.ssh/id_ed25519)" -ForegroundColor Green
} elseif ($KeyFile -ne "") {
    $signerArgs += @("--key-file", $KeyFile)
    Write-Host "Mode: CUSTOM KEY FILE ($KeyFile)" -ForegroundColor Green
} else {
    $signerArgs += @("--comment", $Comment)
    Write-Host "Mode: EPHEMERAL IDENTITY ($Comment)" -ForegroundColor Green
}

$signerProc = Start-Process -FilePath $signerBin -ArgumentList $signerArgs -NoNewWindow -PassThru
Start-Sleep -Milliseconds 800

Write-Host "Starting Humbled SSH-Agent Adapter on $PipeName..." -ForegroundColor Yellow
$agentProc = Start-Process -FilePath $agentBin -ArgumentList "--signer", "127.0.0.1:$SignerPort", "--pipe", $PipeName -NoNewWindow -PassThru
Start-Sleep -Milliseconds 800

# Retrieve active public key
$infoOut = & $bridgeBin --info --target 127.0.0.1:$SignerPort 2>&1
$authLine = ($infoOut | Select-String "ssh-ed25519 AAA").ToString().Trim()
$fpLine = ($infoOut | Select-String "SHA256:").ToString().Trim()

# Save state
$stateDir = "N:\hack\humbled\.ai"
$state = [PSCustomObject]@{
    SignerPid = $signerProc.Id
    AgentPid = $agentProc.Id
    PipeName = $PipeName
    SignerPort = $SignerPort
    AuthorizedKeysLine = $authLine
    Fingerprint = $fpLine
    StartedAt = (Get-Date).ToString("o")
}
$state | ConvertTo-Json | Set-Content -Path "$stateDir\humbled_running_state.json"

Write-Host "`n[SUCCESS] Humbled stack is active!" -ForegroundColor Green
Write-Host "Signer PID: $($signerProc.Id) (tcp://127.0.0.1:$SignerPort)"
Write-Host "Agent PID:  $($agentProc.Id) (pipe: $PipeName)"
Write-Host "Active Fingerprint: $fpLine"
Write-Host "`nAuthorized Keys Entry:" -ForegroundColor Cyan
Write-Host "$authLine" -ForegroundColor White
Write-Host "`nTo use with Windows OpenSSH client, run in your shell:" -ForegroundColor Yellow
Write-Host "`$env:SSH_AUTH_SOCK = `"$PipeName`"" -ForegroundColor White
Write-Host "ssh-add.exe -l" -ForegroundColor White
Write-Host "`nTo stop the stack, run: .\tools\windows\cleanup.ps1" -ForegroundColor Gray
Write-Host "================================================================================" -ForegroundColor Cyan
