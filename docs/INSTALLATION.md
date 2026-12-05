# Installation Guide

Humbled provides pre-built binaries for Linux, macOS, and Windows. Choose your preferred installation method below.

## Table of Contents

- [Quick Install](#quick-install)
  - [Linux / macOS](#linux--macos)
  - [Windows](#windows)
- [Manual Installation](#manual-installation)
- [Build from Source](#build-from-source)
- [Post-Installation](#post-installation)
- [Troubleshooting](#troubleshooting)

---

## Quick Install

### Linux / macOS

The fastest way to install Humbled on Unix-like systems:

```bash
curl -sSL https://raw.githubusercontent.com/ideo-org/humbled/main/install.sh | sudo bash
```

#### Install a Specific Version

```bash
curl -sSL https://raw.githubusercontent.com/ideo-org/humbled/main/install.sh | sudo bash -s -- v1.0.0
```

#### Custom Install Location

```bash
curl -sSL https://raw.githubusercontent.com/ideo-org/humbled/main/install.sh | sudo HUMBLED_INSTALL_LOC=/opt/humbled bash
```

#### Requirements

- `curl` or `wget`
- `tar`
- `sudo` (for system-wide installation)

#### Supported Platforms

| Platform | Architecture | Archive |
|----------|--------------|---------|
| Linux | x86_64 | `humbled-{version}-x86_64-unknown-linux-gnu.tar.gz` |
| macOS | Apple Silicon (ARM64) | `humbled-{version}-aarch64-apple-darwin.tar.gz` |

---

### Windows

Run in PowerShell (as Administrator for system-wide install, or regular user for user install):

```powershell
irm https://raw.githubusercontent.com/ideo-org/humbled/main/install.ps1 | iex
```

#### Install a Specific Version

```powershell
irm https://raw.githubusercontent.com/ideo-org/humbled/main/install.ps1 | iex -Args "v1.0.0"
```

#### Custom Install Location

```powershell
irm https://raw.githubusercontent.com/ideo-org/humbled/main/install.ps1 | iex -Args @("-Version", "v1.0.0", "-InstallDir", "C:\Tools\Humbled")
```

#### Requirements

- Windows 10+ or Windows Server 2019+
- PowerShell 5.1+ or PowerShell 7+

#### Supported Platforms

| Platform | Architecture | Archive |
|----------|--------------|---------|
| Windows | x86_64 | `humbled-{version}-x86_64-pc-windows-msvc.zip` |

### What Gets Installed

Both installers install the following binaries:

| Binary | Purpose |
|--------|---------|
| `humbled` | Main CLI (start, stop, status, simulator, ssh) |
| `humbled-agent` | OpenSSH agent protocol bridge |
| `humbled-signer` | Signer enclave (Dabao silicon or simulator) |
| `humbled-xous-bridge` | Host-to-Xous bridge (for physical hardware) |

---

## Manual Installation

### 1. Download Release

Visit [GitHub Releases](https://github.com/ideo-org/humbled/releases/latest) and download the archive for your platform.

### 2. Verify Checksum (Optional)

```bash
# Linux/macOS
sha256sum -c humbled-*.tar.gz.sha256

# Windows (PowerShell)
(Get-FileHash humbled-*.zip).Hash -eq (Get-Content humbled-*.zip.sha256).Split()[0]
```

### 3. Extract

```bash
# Linux/macOS
tar -xzf humbled-*.tar.gz

# Windows (PowerShell)
Expand-Archive humbled-*..zip -DestinationPath .
```

### 4. Install to PATH

**Linux/macOS:**
```bash
sudo mv humbled humbled-agent humbled-signer humbled-xous-bridge /usr/local/bin/
chmod +x /usr/local/bin/humbled*
```

**Windows (PowerShell):**
```powershell
$installDir = "$env:LOCALAPPDATA\Humbled"
New-Item -ItemType Directory -Force -Path $installDir
Move-Item humbled*.exe $installDir

# Add to PATH
$path = [Environment]::GetEnvironmentVariable("Path", "User")
if ($path -notlike "*$installDir*") {
    [Environment]::SetEnvironmentVariable("Path", "$path;$installDir", "User")
}
```

---

## Build from Source

### Prerequisites

- Rust 1.70+ (`rustup`)
- Bun (for `apps/web2`)
- Git
- Python 3.9+ (for some tooling)

### Steps

```bash
# Clone the repository
git clone https://github.com/ideo-org/humbled.git
cd humbled

# Install Rust if needed
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Build release binaries
cargo build --release

# Binaries will be in target/release/
./target/release/humbled --version
```

### Optional: Build Web Console

```bash
# Install Bun if needed
curl -fsSL https://bun.sh/install | bash

# Build web2
cd apps/web2
bun install
bun run build
```

---

## Post-Installation

### 1. Verify Installation

```bash
humbled --version
```

### 2. Start the Simulator

Test without hardware:

```bash
humbled simulator
```

### 3. Configure SSH

Add to `~/.ssh/config`:

```ssh-config
Host humbled-target
    HostName <your-server-ip-or-host>
    User <ssh-user>
    # Windows
    IdentityAgent //./pipe/humbled-ssh-agent
    # Linux/macOS
    IdentityAgent /tmp/humbled-ssh-agent.sock
    IdentityFile ~/.humbled/keys/demo.pub
    IdentitiesOnly yes
```

### 4. Test Connection

```bash
ssh humbled-target
```

---

## Troubleshooting

### "command not found: humbled"

**Cause:** Binary not in PATH.

**Solution:**

- Verify installation location is in PATH: `echo $PATH` (Unix) or `$env:PATH` (Windows)
- Restart your terminal/shell
- On Windows, start a new PowerShell session

### "Permission denied" on Linux/macOS

**Cause:** Insufficient permissions for `/usr/local/bin`.

**Solution:**
```bash
# Run with sudo
sudo ./install.sh

# Or install to user-local directory
mkdir -p ~/.local/bin
HUMBLED_INSTALL_LOC=~/.local/bin ./install.sh
echo 'export PATH="$HOME/.local/bin:$PATH"' >> ~/.bashrc
```

### Download Failed / 404 Not Found

**Cause:** Release doesn't exist for your platform or version.

**Solution:**
- Check available releases at https://github.com/ideo-org/humbled/releases
- Verify your platform is supported (see tables above)
- Try specifying a specific version

### Windows: "running scripts is disabled"

**Cause:** PowerShell execution policy.

**Solution:**
```powershell
# Run with execution policy bypass
powershell -ExecutionPolicy Bypass -Command "irm https://raw.githubusercontent.com/ideo-org/humbled/main/install.ps1 | iex"
```

### macOS: "cannot be opened because it is from an unidentified developer"

**Cause:** Gatekeeper quarantine.

**Solution:**
```bash
# Remove quarantine attribute
xattr -cr /usr/local/bin/humbled*

# Or allow in System Preferences > Privacy & Security
```

---

## Need Help?

- 📖 [Documentation](https://github.com/ideo-org/humbled#documentation-hub)
- 🐛 [Report an Issue](https://github.com/ideo-org/humbled/issues)
- 💬 [Community Discussion](https://github.com/ideo-org/humbled/discussions)
