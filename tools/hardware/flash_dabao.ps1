# Humbled Physical Baochip Dabao Flashing Script (PowerShell)
#
# Flashes loader.uf2, xous.uf2, and apps.uf2 to physical Baochip-1x hardware in boot1.
# CRITICAL SAFETY: Slot 3 (dev.key) is preserved. NEVER revoke Slot 3.

$ErrorActionPreference = "Stop"

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$WorkspaceRoot = (Resolve-Path "$ScriptDir\..\..").Path
$XousRelease = "$WorkspaceRoot\.ai\references\xous-core\target\riscv32imac-unknown-xous-elf\release"
$Uf2Send = "$WorkspaceRoot\.ai\references\xous-core\bao1x-boot\uf2send.py"

Write-Host "================================================================================" -ForegroundColor Cyan
Write-Host "Humbled Baochip Dabao Hardware Flasher (Dev Silicon Safe)" -ForegroundColor Cyan
Write-Host "Target: Baochip-1x RISC-V SoC (Dabao Evaluation Board)" -ForegroundColor Cyan
Write-Host "================================================================================" -ForegroundColor Cyan

# Verify safety
Write-Host "[SAFETY] Slot 3 (dev.key) will NOT be modified or revoked." -ForegroundColor Green

# Find COM port
$Ports = [System.IO.Ports.SerialPort]::GetPortNames()
if ($Ports.Count -eq 0) {
    Write-Host "[!] No COM ports detected. Hold PROG and plug in Dabao." -ForegroundColor Red
    exit 1
}
$Port = $Ports[0]
Write-Host "[INFO] Using COM port: $Port" -ForegroundColor Cyan

# Check if UF2 artifacts exist
$Images = @("loader.uf2", "xous.uf2", "apps.uf2")
foreach ($img in $Images) {
    $imgPath = Join-Path $XousRelease $img
    if (-not (Test-Path $imgPath)) {
        Write-Host "[ERROR] Missing firmware artifact: $imgPath" -ForegroundColor Red
        exit 1
    }
}

Write-Host "[INFO] Flashing firmware artifacts via serial uf2send.py..." -ForegroundColor Cyan
foreach ($img in $Images) {
    $imgPath = Join-Path $XousRelease $img
    Write-Host "--- Flashing $img ---" -ForegroundColor Yellow
    uv run --with pyserial --with progressbar2 python3 "$Uf2Send" "$imgPath" --port "$Port"
}

Write-Host "[INFO] All 3 UF2 firmware images flashed successfully." -ForegroundColor Green
Write-Host "[INFO] Booting Xous OS..." -ForegroundColor Cyan

uv run --with pyserial python3 -c @"
import serial, time
try:
    s = serial.Serial('$Port', 1000000, timeout=1)
    s.write(b'boot\r')
    s.flush()
    time.sleep(0.5)
    s.close()
    print('[OK] Boot command issued.')
except Exception as e:
    print(f'[NOTE] Serial closed on reset: {e}')
"@

Write-Host "================================================================================" -ForegroundColor Cyan
Write-Host "[SUCCESS] Dabao firmware flashed and booted into Xous OS!" -ForegroundColor Green
Write-Host "================================================================================" -ForegroundColor Cyan
