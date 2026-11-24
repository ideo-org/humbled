<#
.SYNOPSIS
    Ensures that the Humbled agent stack is running before an SSH connection.
    Called automatically by OpenSSH via Match exec in ~/.ssh/config.
#>
$ErrorActionPreference = "SilentlyContinue"

$pipePath = "\\.\pipe\humbled-ssh-agent"
$isPipeAlive = [System.IO.File]::Exists($pipePath)

if (-not $isPipeAlive) {
    # Check if humbled processes are already running
    $running = Get-Process -Name "humbled-agent" -ErrorAction SilentlyContinue
    if (-not $running) {
        # Launch start-humbled.ps1 in the background without popping up a window
        Start-Process powershell -ArgumentList "-WindowStyle", "Hidden", "-ExecutionPolicy", "Bypass", "-File", "N:\hack\humbled\tools\windows\start-humbled.ps1", "-Primary" -WindowStyle Hidden
        
        # Wait up to 3 seconds for pipe to become available
        for ($i = 0; $i -lt 30; $i++) {
            Start-Sleep -Milliseconds 100
            if ([System.IO.File]::Exists($pipePath)) {
                break
            }
        }
    }
}

exit 0
