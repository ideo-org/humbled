# Lab Report EXP-001: Baochip Dabao Firmware Flashing on macOS

**Date:** 2026-11-28  
**Hardware:** Baochip-1x (Dabao Evaluation Board, Serial `ZN1ZB0`, USB VID `0x1d50`, PID `0x6196` in `boot1` / `0x6197` in Xous)  
**Host:** macOS (Apple Silicon)

---

## 1. Aim
Flash the custom Humbled Xous firmware (`loader.uf2`, `xous.uf2`, `apps.uf2` containing `dabao-console` with the `humbled` enclave commands) onto physical Baochip Dabao silicon and boot into Xous OS.

## 2. Hypothesis
1. Holding `PROG` while plugging in (or tapping `RESET`) mounts `/Volumes/BAOCHIP` as a FAT32 UF2 drive.
2. Copying `loader.uf2`, `xous.uf2`, and `apps.uf2` to `/Volumes/BAOCHIP/` and running `sync` will write all three images to RRAM and boot Xous.

## 3. Apparatus & Setup
- Baochip Dabao connected via USB-C to macOS
- Built UF2 artifacts in `.ai/references/xous-core/target/riscv32imac-unknown-xous-elf/release/`:
  - `loader.uf2` (483 blocks, `0x60060000`)
  - `xous.uf2` (4,355 blocks, `0x6009fd00`)
  - `apps.uf2` (1,475 blocks, `0x602ffd00`)
- Serial UF2 uploader: `.ai/references/xous-core/bao1x-boot/uf2send.py`

## 4. Procedure
1. Attempted USB Mass Storage copy (`cp` / `shutil.copyfile` + `sync`) to `/Volumes/BAOCHIP/`.
2. Inspected `bao1x-boot/boot1` source (`handlers.rs` and `repl.rs`).
3. Switched to serial UF2 transfer using `uf2send.py` at `1,000,000` baud on `/dev/cu.usbmodemZN1ZB01`, followed by issuing `boot\r` over serial.

## 5. Observation
- **USB Mass Storage attempt:**
  - `boot1` does **not** auto-reboot after receiving UF2 blocks; `/Volumes/BAOCHIP` remained mounted, causing a watcher loop to repeatedly overwrite `firmware.uf2`.
  - Interrupting a large write left macOS `msdosfs` / USB Mass Storage commands (`rm -f /Volumes/BAOCHIP/firmware.uf2`, `ls -la /Volumes/BAOCHIP/`) stuck in uninterruptible kernel I/O wait (`U+` state).
- **Serial UF2 attempt (`uf2send.py`):**
  - `loader.uf2`: `483/483` blocks (`100.0%`, `0` retries, `~5s`)
  - `xous.uf2`: `4355/4355` blocks (`100.0%`, `0` retries)
  - `apps.uf2`: `1475/1475` blocks (`100.0%`, `0` retries, `17s`)
  - Issuing `boot\r` caused `/dev/cu.usbmodemZN1ZB01` to disconnect (`Errno 6: Device not configured`) and re-enumerate as `/dev/cu.usbmodemZN1ZB03`.
  - Querying `ver` and `humbled info` returned:
    ```text
    ver [xous]
    HUMBLED_INFO:chip=bao1x:os=xous:owc=1:tampered=false:trng_hex=cf7a0a16:pub=8514cf45c1fe9c528180322839cca919589110a6385f5faaa01aad40017d8c89
    ```

## 6. Inference
- **Mistake learned:** Assuming `boot1` behaves like RP2040/UF2 bootloaders that auto-eject/reboot on file copy, and trusting macOS FAT32 VFS caching for multi-megabyte virtual UMS disks.
- `boot1`'s CDC-ACM serial `uf2 <base64>\r` endpoint verifies every 512-byte block with an explicit `Wrote 256 to 0x...` ACK, completely bypassing macOS VFS/Spotlight stalls.
- Furthermore, `boot1` requires an explicit `boot\r` (or `RESET` tap without `PROG`) to jump to Xous OS, and USB enumerates under a different device suffix (`ZN1ZB01` in `boot1` vs. `ZN1ZB03` in Xous).

## 7. Outcome
**PASS.** Packaged into [tools/hardware/flash_dabao.sh](../../tools/hardware/flash_dabao.sh) and [tools/hardware/flash_dabao.ps1](../../tools/hardware/flash_dabao.ps1), and documented in [docs/macos-dabao-setup.md](../../docs/macos-dabao-setup.md).
