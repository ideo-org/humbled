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
Get-Process -Name "python" -ErrorAction SilentlyContinue | ForEach-Object {
    try {
        $cmd = (Get-CimInstance Win32_Process -Filter "ProcessId = $($_.Id)" -ErrorAction SilentlyContinue).CommandLine
        if ($cmd -like "*apps/web/server.py*" -or $cmd -like "*test_sshd.py*") {
            Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue
            Write-Host "[CLEANUP] Stopped python server PID $($_.Id)" -ForegroundColor Green
        }
    } catch {}
}

# Remove running state file
$stateFile = "N:\hack\humbled\.ai\humbled_running_state.json"
if (Test-Path $stateFile) {
    Remove-Item -Force $stateFile -ErrorAction SilentlyContinue
    Write-Host "[CLEANUP] Removed running state file" -ForegroundColor Green
}

Write-Host "[CLEANUP] Environment is clean." -ForegroundColor Green
