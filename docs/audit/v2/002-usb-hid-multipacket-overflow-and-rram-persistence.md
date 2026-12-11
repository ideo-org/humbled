# Audit v2-002: USB HID Multi-Packet Overflow & RRAM Persistence Verification

**Date:** 2026-12-11  
**Target:** Physical Baochip-1x (Dabao) (`VID=0x1D50`, `PID=0x6197`, `UsagePage=0xF1D0`)  
**Status:** Resolved & Verified on Hardware Silicon

---

## 1. Problem & Observed Failures

After migrating the `1P*` enclave out of `dabao-console` into a standalone Xous OS application (`humbled-enclave` over USB HID), `humbled-signer --serial hid` failed to attach to the physical Baochip:

```text
[WARN] USB HID probe failed: Timed out waiting for Dabao HID response
```

### Diagnostic Breakdown
Testing individual `HMBL-HID` opcodes directly against the physical Baochip (`0x1D50:0x6197`, `usage_page=0xF1D0`) revealed a sharp packet-count threshold:

| Opcode | Payload Size | HID Packets (64B) | Result |
|--------|-------------|-------------------|--------|
| `Ping` (`op=0`) | 14 bytes | 1 | Succeeded |
| `GetVersion` (`op=1`) | 186 bytes | 4 | Succeeded |
| `GetDabaoTelemetry` (`op=18`) | 375 bytes | 7 | Succeeded |
| `GetPublicKey` (`op=3`) | 562 bytes | 10 | **Timed out after packet 7** |

Specifically, `GetPublicKey` (`op=3`) returned packets `seq=0` through `seq=7` (8 packets) and timed out waiting for `seq=8`.

---

## 2. Root Cause

In `lib/xous-core/apps-dabao/humbled-enclave/src/main.rs`, multi-packet `HMBL-HID` responses were sent in a tight loop:

```rust
for pkt in packets {
    let mut out = RawFidoReport::default();
    out.packet.copy_from_slice(&pkt);
    usb_dev.u2f_send(out)?;
}
```

Inside `lib/xous-core/services/usb-bao1x/src/hw.rs` (`UsbIrqReq::FidoTx` IRQ handler):

```rust
while let Some(u2f_msg) = usb.fido_tx_queue.borrow_mut().pop_front() {
    u2f.write_report(&u2f_msg).ok();
}
```

`u2f.write_report(&u2f_msg).ok()` silently discards `WouldBusy` / endpoint-overflow errors when reports are queued faster than the USB Full-Speed host polls the HID IN endpoint. Bursting 10 packets back-to-back (<1 ms) overflowed the 8-packet buffer capacity, dropping packets `8` and `9`.

---

## 3. Resolution

Added 5 ms inter-packet pacing in `lib/xous-core/apps-dabao/humbled-enclave/src/main.rs` between multi-packet `u2f_send` calls:

```rust
for (idx, pkt) in packets.iter().enumerate() {
    if idx > 0 {
        timer.sleep_ms(5).ok();
    }
    let mut out = RawFidoReport::default();
    out.packet.copy_from_slice(pkt);
    if let Err(e) = usb_dev.u2f_send(out) {
        log::warn!("humbled-enclave: u2f_send error: {:?}", e);
        break;
    }
}
```

Rebuilt `apps.uf2` (`cargo xtask dabao --app humbled-enclave --offline`) and flashed to physical Baochip (`2659/2659` blocks, 0 retries).

---

## 4. Hardware Verification Results

1. **USB HID Attachment (`humbled-signer --serial hid`):**
   - Attached `[REAL HARDWARE SILICON] Physical Baochip Dabao attached over USB HID (bao1x, xous-hid)!`
2. **Full Stack (`just humbled start`):**
   - `GET /api/info`: `"hardware_serial_attached": true`
   - `ssh-add -l`: `256 SHA256:xzxj3rB+L6rTrjFai6ai7lzKmM2MNZe7yQfPOYv8eNM dabao@humbled-chip (ED25519)`
3. **Onboarding & RRAM Sealing (`POST /api/onboarding`):**
   - Sealed enclave (`"onboarded": true`, `"legend_rotation": "enclave-sealed"`) with fingerprint `SHA256:7lXT/TTtEu4vUXrpd9gTYTuHxFASx9MBYwzikdJct9g`.
4. **Reboot Persistence (Physical `RESET`):**
   - After hardware reset, `GET /api/info`, `GET /api/onboarding`, and `ssh-add -l` all returned `"onboarded": true` and the identical sealed identity `SHA256:7lXT/TTtEu4vUXrpd9gTYTuHxFASx9MBYwzikdJct9g`.
