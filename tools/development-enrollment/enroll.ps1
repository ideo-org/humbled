<#
.SYNOPSIS
    Humbled Development Seed Provisioning Script (PRD v0.5)
.DESCRIPTION
    Generates a cryptographically strong 20-byte TOTP seed and writes
    the [authentication] configuration to ~/.humbled/config.toml.
.PARAMETER Force
    Overwrites existing configuration if present.
.PARAMETER Local
    Writes to .humbled/config.toml in current workspace instead of user profile.
#>
[CmdletBinding()]
param(
    [switch]$Force,
    [switch]$Local,
    [string]$Path
)

$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$pythonScript = Join-Path $scriptDir "enroll.py"

$cmdArgs = @()
if ($Force) { $cmdArgs += "--force" }
if ($Local) { $cmdArgs += "--local" }
if ($Path)  { $cmdArgs += "--path", $Path }

python $pythonScript @cmdArgs
