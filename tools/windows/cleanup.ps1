<#
.SYNOPSIS
    Humbled Cleanup Script
    Terminates background services, agents, test SSH servers, and removes temporary state.
#>

Write-Host "[CLEANUP] Stopping Humbled processes..." -ForegroundColor Yellow

$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path

# 1. Kill tracked PIDs from running state file
$stateFile = Join-Path $RepoRoot ".ai\humbled_running_state.json"
if (Test-Path $stateFile) {
    try {
        $state = Get-Content $stateFile -Raw | ConvertFrom-Json
        foreach ($pidProp in @($state.SignerPid, $state.WebPid, $state.AgentPid)) {
            if ($pidProp) {
                Stop-Process -Id $pidProp -Force -ErrorAction SilentlyContinue
            }
        }
    } catch {}
    Remove-Item -Force $stateFile -ErrorAction SilentlyContinue
    Write-Host "[CLEANUP] Stopped tracked PIDs and removed state file." -ForegroundColor Green
}

# 2. Stop any remaining Humbled process binaries by name
$processNames = @("humbled-signer", "humbled-agent", "xous-kernel", "xous-names", "xous-log")
foreach ($procName in $processNames) {
    $procs = Get-Process -Name $procName -ErrorAction SilentlyContinue
    if ($procs) {
        $count = $procs.Count
        $procs | Stop-Process -Force -ErrorAction SilentlyContinue
        Write-Host "[CLEANUP] Stopped $count instance(s) of $procName" -ForegroundColor Green
    }
}

# 3. Kill any process listening on ports 44555, 9999, or legacy 44556 (signer & web server)
try {
    Get-NetTCPConnection -LocalPort 44555, 9999, 44556 -ErrorAction SilentlyContinue | ForEach-Object {
        Stop-Process -Id $_.OwningProcess -Force -ErrorAction SilentlyContinue
    }
} catch {}

Write-Host "[CLEANUP] Environment is clean." -ForegroundColor Green
