# Humbled Installer for Windows
# https://github.com/ideo-org/humbled
#
# Usage (PowerShell):
#   irm https://raw.githubusercontent.com/ideo-org/humbled/main/install.ps1 | iex
#   irm https://raw.githubusercontent.com/ideo-org/humbled/main/install.ps1 | iex -Args "v1.0.0"

param(
    [string]$Version = "",
    [string]$InstallDir = "",
    [string]$BinaryDir = ""
)

$ErrorActionPreference = "Stop"
$GITHUB_ORG = "ideo-org"
$GITHUB_REPO = "humbled"

# Default install location
if ([string]::IsNullOrEmpty($InstallDir)) {
    $InstallDir = "$env:LOCALAPPDATA\Humbled"
}

function Write-Banner {
    Write-Host ""
    Write-Host "    _    _           _                   _           _   " -ForegroundColor Cyan
    Write-Host "   | |  | |         | |                 | |         | |  " -ForegroundColor Cyan
    Write-Host "   | |__| | ___  ___| |_ _ __ _   _  ___| |__   ___ | |_ " -ForegroundColor Cyan
    Write-Host "   |  __  |/ _ \/ __| __| '__| | | |/ __| '_ \ / _ \| __|" -ForegroundColor Cyan
    Write-Host "   | |  | |  __/ (__| |_| |  | |_| | (__| | | | (_) | |_ " -ForegroundColor Cyan
    Write-Host "   |_|  |_|\___|\___|\__|_|   \__,_|\___|_| |_|\___/ \__|" -ForegroundColor Cyan
    Write-Host ""
    Write-Host "Hardware-Enforced SSH Authentication" -ForegroundColor White
    Write-Host ""
}

function Write-Info {
    param([string]$Message)
    Write-Host "[INFO] " -ForegroundColor Green -NoNewline
    Write-Host $Message
}

function Write-Warning {
    param([string]$Message)
    Write-Host "[WARN] " -ForegroundColor Yellow -NoNewline
    Write-Host $Message
}

function Write-Error {
    param([string]$Message)
    Write-Host "[ERROR] " -ForegroundColor Red -NoNewline
    Write-Host $Message
}

function Get-LatestRelease {
    $releaseUrl = "https://api.github.com/repos/$GITHUB_ORG/$GITHUB_REPO/releases/latest"
    
    Write-Info "Fetching latest release from GitHub..."
    
    try {
        $response = Invoke-RestMethod -Uri $releaseUrl -Headers @{ "User-Agent" = "Humbled-Installer" }
        $latestVersion = $response.tag_name
        Write-Info "Latest release: $latestVersion"
        return $latestVersion
    } catch {
        Write-Error "Could not determine latest release version"
        Write-Warning "You may need to specify a version manually:"
        Write-Host "  irm ... | iex -Args 'v1.0.0'"
        throw
    }
}

function Get-PlatformInfo {
    $arch = $env:PROCESSOR_ARCHITECTURE
    if ($arch -eq "AMD64") {
        $arch = "x86_64"
    }
    
    return @{
        Arch = $arch
        Target = "x86_64-pc-windows-msvc"
    }
}

function Install-Humbled {
    param([string]$Version)
    
    $platform = Get-PlatformInfo
    $archiveName = "humbled-$Version-$($platform.Target).zip"
    $downloadUrl = "https://github.com/$GITHUB_ORG/$GITHUB_REPO/releases/download/$Version/$archiveName"
    
    Write-Info "Detected: $($platform.Arch) Windows"
    Write-Info "Downloading: $downloadUrl"
    
    # Create temp directory
    $tempDir = New-Item -ItemType Directory -Path "$env:TEMP\humbled-install" -Force
    
    # Download archive
    $archivePath = Join-Path $tempDir $archiveName
    try {
        Invoke-WebRequest -Uri $downloadUrl -OutFile $archivePath -UseBasicParsing
    } catch {
        Write-Error "Download failed. The release may not exist for your platform."
        Write-Host "Available releases: https://github.com/$GITHUB_ORG/$GITHUB_REPO/releases"
        throw
    }
    
    Write-Info "Extracting binaries..."
    
    # Extract
    $extractDir = Join-Path $tempDir "extracted"
    Expand-Archive -Path $archivePath -DestinationPath $extractDir -Force
    
    # Create install directory
    if (-not (Test-Path $InstallDir)) {
        New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
    }
    
    Write-Info "Installing to $InstallDir..."
    
    # Copy binaries
    $binaries = @("humbled.exe", "humbled-agent.exe", "humbled-signer.exe", "humbled-xous-bridge.exe")
    foreach ($binary in $binaries) {
        $src = Get-ChildItem -Path $extractDir -Filter $binary -Recurse | Select-Object -First 1
        if ($src) {
            Copy-Item $src.FullName $InstallDir -Force
            Write-Info "Installed: $binary"
        }
    }
    
    # Cleanup
    Remove-Item $tempDir -Recurse -Force -ErrorAction SilentlyContinue
    
    # Add to PATH if requested
    $pathEnv = [Environment]::GetEnvironmentVariable("Path", "User")
    if ($pathEnv -notlike "*$InstallDir*") {
        Write-Info "Adding $InstallDir to user PATH..."
        [Environment]::SetEnvironmentVariable("Path", "$pathEnv;$InstallDir", "User")
        Write-Warning "Please restart your terminal for PATH changes to take effect"
    }
    
    # Verify
    $humbledExe = Join-Path $InstallDir "humbled.exe"
    if (Test-Path $humbledExe) {
        Write-Info "Installation successful!"
        & $humbledExe --version 2>$null
    } else {
        Write-Error "Installation failed"
        throw "Binary not found after installation"
    }
}

function Write-PostInstall {
    Write-Host ""
    Write-Host "╔══════════════════════════════════════════════════════════════════╗" -ForegroundColor Green
    Write-Host "║                    Installation Complete!                        ║" -ForegroundColor Green
    Write-Host "╚══════════════════════════════════════════════════════════════════╝" -ForegroundColor Green
    Write-Host ""
    Write-Host "Quick Start:"
    Write-Host ""
    Write-Host "  1. Start the simulator (dev mode, no hardware needed):"
    Write-Host "     " -NoNewline
    Write-Host "humbled simulator" -ForegroundColor Green
    Write-Host ""
    Write-Host "  2. Configure SSH (~/.ssh/config):"
    Write-Host "     Host humbled-target"
    Write-Host "         HostName <your-server>"
    Write-Host "         IdentityAgent //./pipe/humbled-ssh-agent"
    Write-Host "         IdentityFile ~/.humbled/keys/demo.pub"
    Write-Host ""
    Write-Host "  3. Connect:"
    Write-Host "     " -NoNewline
    Write-Host "ssh humbled-target" -ForegroundColor Green
    Write-Host ""
    Write-Host "Documentation:"
    Write-Host "  - README:      https://github.com/ideo-org/humbled#readme"
    Write-Host "  - Demo:        https://github.com/ideo-org/humbled/blob/main/docs/humbled/demo.md"
    Write-Host "  - Web Console: https://app.humbled.ideomind.org"
    Write-Host ""
    Write-Host "Community & Support:"
    Write-Host "  - Star us:  https://github.com/ideo-org/humbled"
    Write-Host "  - Issues:   https://github.com/ideo-org/humbled/issues"
    Write-Host ""
}

# Main
Write-Banner

try {
    # Get version if not specified
    if ([string]::IsNullOrEmpty($Version)) {
        $Version = Get-LatestRelease
    }
    
    Write-Info "Installing Humbled $Version..."
    Install-Humbled -Version $Version
    Write-PostInstall
    
} catch {
    Write-Error $_.Exception.Message
    exit 1
}
