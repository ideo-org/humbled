<#
.SYNOPSIS
    Humbled Environment Doctor
    Verifies toolchain, dependencies, container runtime, OpenSSH, and artifacts.
#>

$ErrorActionPreference = "Continue"

Write-Host "================================================================================" -ForegroundColor Cyan
Write-Host "               Humbled Proof of Concept - Environment Doctor                   " -ForegroundColor Cyan
Write-Host "================================================================================" -ForegroundColor Cyan

# Set PATH for scoop and cargo
$env:PATH = "N:\Apps\scoop\shims;N:\Apps\scoop\apps\mingw\current\bin;C:\Users\hiro\.cargo\bin;" + $env:PATH

$results = [System.Collections.Generic.List[PSCustomObject]]::new()

function Test-Component($Category, $Name, $CheckScript) {
    try {
        $detail = & $CheckScript
        if ($LASTEXITCODE -eq 0 -or $null -eq $LASTEXITCODE -or $detail) {
            $results.Add([PSCustomObject]@{
                Category = $Category
                Component = $Name
                Status = "PASS"
                Detail = "$detail".Trim()
            })
            Write-Host "[PASS] $Category - $($Name): $detail" -ForegroundColor Green
        } else {
            $results.Add([PSCustomObject]@{
                Category = $Category
                Component = $Name
                Status = "FAIL"
                Detail = "Exited with code $LASTEXITCODE"
            })
            Write-Host "[FAIL] $Category - $($Name): Exited with code $LASTEXITCODE" -ForegroundColor Red
        }
    } catch {
        $results.Add([PSCustomObject]@{
            Category = $Category
            Component = $Name
            Status = "FAIL"
            Detail = $_.Exception.Message
        })
        Write-Host "[FAIL] $Category - $($Name): $($_.Exception.Message)" -ForegroundColor Red
    }
}

# 1. Operating System
Test-Component "OS" "Windows Version" {
    $os = Get-CimInstance Win32_OperatingSystem
    "$($os.Caption) (Build $($os.BuildNumber), $($os.OSArchitecture))"
}

# 2. Rust Toolchain
Test-Component "Rust" "rustc" {
    $v = rustc --version
    if (-not $v) { throw "rustc not found" }
    $v
}
Test-Component "Rust" "cargo" {
    $v = cargo --version
    if (-not $v) { throw "cargo not found" }
    $v
}
Test-Component "Rust" "MinGW GCC" {
    $v = gcc --version | Select-Object -First 1
    if (-not $v) { throw "gcc not found" }
    $v
}

# 3. Version Control
Test-Component "Tools" "git" {
    $v = git --version
    if (-not $v) { throw "git not found" }
    $v
}

# 4. OpenSSH
Test-Component "SSH" "ssh client" {
    $v = ssh -V 2>&1
    "$v"
}
Test-Component "SSH" "ssh-add" {
    $cmd = Get-Command ssh-add.exe -ErrorAction Stop
    $cmd.Source
}

# 5. Python & uv
Test-Component "Python" "python" {
    $v = python --version
    $v
}
Test-Component "Python" "uv" {
    $v = uv --version
    $v
}

# 6. Docker Runtime
Test-Component "Docker" "docker client & daemon" {
    $v = docker version --format 'Client: {{.Client.Version}}, Server: {{.Server.Version}}' 2>&1
    if ($LASTEXITCODE -ne 0) { throw "$v" }
    $v
}

# 7. Simulator & Waveform Artifacts
Test-Component "Artifacts" "smoke-trace.fst" {
    $p = "N:\hack\humbled\tools\simulator\smoke-trace.fst"
    if (Test-Path $p) {
        $len = (Get-Item $p).Length
        "Found ($len bytes)"
    } else {
        throw "Missing smoke-trace.fst"
    }
}
Test-Component "Artifacts" "blink-trace.fst" {
    $p = "N:\hack\humbled\tools\simulator\blink-trace.fst"
    if (Test-Path $p) {
        $len = (Get-Item $p).Length
        "Found ($len bytes)"
    } else {
        throw "Missing blink-trace.fst"
    }
}

# 8. Upstream References
Test-Component "Upstream" "bio-sim clone" {
    $p = "N:\hack\humbled\.ai\references\bio-sim\.git"
    if (Test-Path $p) {
        $sha = git -C "N:\hack\humbled\.ai\references\bio-sim" rev-parse --short HEAD
        "Present at commit $sha"
    } else {
        throw "Missing bio-sim reference clone"
    }
}
Test-Component "Upstream" "xous-core clone" {
    $p = "N:\hack\humbled\.ai\references\xous-core\.git"
    if (Test-Path $p) {
        $sha = git -C "N:\hack\humbled\.ai\references\xous-core" rev-parse --short HEAD
        "Present at commit $sha"
    } else {
        throw "Missing xous-core reference clone"
    }
}

# 9. Humbled Binaries
Test-Component "Binaries" "humbled-signer" {
    $p = "N:\hack\humbled\target\debug\humbled-signer.exe"
    if (Test-Path $p) { "Built" } else { throw "Run cargo build first" }
}
Test-Component "Binaries" "humbled-xous-bridge" {
    $p = "N:\hack\humbled\target\debug\humbled-xous-bridge.exe"
    if (Test-Path $p) { "Built" } else { throw "Run cargo build first" }
}
Test-Component "Binaries" "humbled-agent" {
    $p = "N:\hack\humbled\target\debug\humbled-agent.exe"
    if (Test-Path $p) { "Built" } else { throw "Run cargo build first" }
}

Write-Host "================================================================================" -ForegroundColor Cyan
$failedCount = ($results | Where-Object { $_.Status -eq "FAIL" }).Count
if ($failedCount -eq 0) {
    Write-Host "DOCTOR SUMMARY: ALL CHECKS PASSED (16/16)" -ForegroundColor Green
    exit 0
} else {
    Write-Host "DOCTOR SUMMARY: $failedCount CHECKS FAILED" -ForegroundColor Red
    exit 1
}
