<#
.SYNOPSIS
    Humbled Stack Status Checker
    Reports state of hosted signer and SSH agent background processes.
#>

$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
$stateFile = Join-Path $RepoRoot ".ai\humbled_running_state.json"
$signer = Get-Process humbled-signer -ErrorAction SilentlyContinue
$agent = Get-Process humbled-agent -ErrorAction SilentlyContinue

Write-Host "================================================================================" -ForegroundColor Cyan
Write-Host "                           Humbled Stack Status                                " -ForegroundColor Cyan
Write-Host "================================================================================" -ForegroundColor Cyan

if ($signer) {
    Write-Host "[RUNNING] Signer PID: $($signer.Id)" -ForegroundColor Green
} else {
    Write-Host "[STOPPED] Signer is not running" -ForegroundColor Red
}

if ($agent) {
    Write-Host "[RUNNING] Agent PID:  $($agent.Id)" -ForegroundColor Green
} else {
    Write-Host "[STOPPED] Agent is not running" -ForegroundColor Red
}

if (Test-Path $stateFile) {
    Write-Host "`nActive Stack Configuration:" -ForegroundColor Yellow
    try {
        $state = Get-Content $stateFile -Raw | ConvertFrom-Json
        Write-Host "Pipe Name:       $($state.PipeName)" -ForegroundColor White
        Write-Host "Signer TCP Port: $($state.SignerPort)" -ForegroundColor White
        Write-Host "Fingerprint:     $($state.Fingerprint)" -ForegroundColor White
        Write-Host "Authorized Key:  $($state.AuthorizedKeysLine)" -ForegroundColor White
        Write-Host "Started At:      $($state.StartedAt)" -ForegroundColor Gray
    } catch {
        Get-Content $stateFile | Write-Host
    }
} else {
    Write-Host "`nNo active state file found ($stateFile)." -ForegroundColor Gray
}

Write-Host "================================================================================" -ForegroundColor Cyan
