<#
.SYNOPSIS
    Humbled Development Seed Rotation Script (PRD v0.5)
.DESCRIPTION
    Rotates the development TOTP seed, updating ~/.humbled/config.toml
    and resetting the microkernel replay state.
.PARAMETER Local
    Rotates .humbled/config.toml in current workspace instead of user profile.
#>
[CmdletBinding()]
param(
    [switch]$Local,
    [string]$Path
)

$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$pythonScript = Join-Path $scriptDir "rotate.py"

$cmdArgs = @()
if ($Local) { $cmdArgs += "--local" }
if ($Path)  { $cmdArgs += "--path", $Path }

python $pythonScript @cmdArgs
