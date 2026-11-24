<#
.SYNOPSIS
    Humbled Cleanup Script
    Terminates background services, agents, test SSH servers, and removes temporary state.
#>

Write-Host "[CLEANUP] Stopping Humbled processes..." -ForegroundColor Yellow

$processNames = @("humbled-signer", "humbled-agent", "xous-kernel", "xous-names", "xous-log")
foreach ($procName in $processNames) {
    $procs = Get-Process -Name $procName -ErrorAction SilentlyContinue
    if ($procs) {
        $count = $procs.Count
        $procs | Stop-Process -Force -ErrorAction SilentlyContinue
        Write-Host "[CLEANUP] Stopped $count instance(s) of $procName" -ForegroundColor Green
    }
}

# Stop any running python web servers or test ssh daemons
Get-CimInstance Win32_Process -Filter "CommandLine LIKE '%apps/web/server.py%' OR CommandLine LIKE '%test_sshd.py%'" -ErrorAction SilentlyContinue | ForEach-Object {
    Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue
    Write-Host "[CLEANUP] Stopped python server PID $($_.ProcessId)" -ForegroundColor Green
}

# Free port 9999 and 44555 if held
Get-NetTCPConnection -LocalPort 9999, 44555, 44556 -ErrorAction SilentlyContinue | ForEach-Object {
    Stop-Process -Id $_.OwningProcess -Force -ErrorAction SilentlyContinue
}

# Remove running state file
$stateFile = "N:\hack\humbled\.ai\humbled_running_state.json"
if (Test-Path $stateFile) {
    Remove-Item -Force $stateFile -ErrorAction SilentlyContinue
    Write-Host "[CLEANUP] Removed running state file" -ForegroundColor Green
}

Write-Host "[CLEANUP] Environment is clean." -ForegroundColor Green
