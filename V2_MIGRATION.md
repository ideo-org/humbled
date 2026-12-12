# Humbled v2 Migration Guide: From `dabao-console` to Standalone `humbled-enclave`

> **Comprehensive Engineering Postmortem, Architecture Specification & Hardware Bring-Up Story**
>
> Covers the end-to-end migration of Humbled's authoritative `1P*` superposition state machine onto **Baochip-1x (Dabao / Xous OS)** silicon: the battles inside `dabao-console`, pivoting to a standalone Xous application (`humbled-enclave`) modeled on [`RailBao`](.ai/references/RailBao/README.md), replacing hex-over-CDC-ACM with binary 64-byte USB HID (`HMBL-HID`), evolving at-rest RRAM sealing from `HB01` → `HB02` → `HB03` so users **never** re-enter their passphrase after onboarding, bringing up the ESP32 BLE ↔ UART2 bridge, and fighting through physical silicon bench debugging without a hardware UART dongle.

---

## 1. Executive Summary & Migration Timeline

Humbled's security guarantee — *"Your laptop can ask. The chip decides."* — requires the `1P*` state machine, cryptographic seeds, constant-time challenge verification, and throttling to live inside hardware silicon rather than host RAM. While v1's host `SignerService` and initial Dabao prototype proved the protocol end-to-end, pushing multi-round `1P*` traffic onto real Baochip-1x hardware exposed structural limits in Xous's default `dabao-console` REPL.

### What Changed in v2

1. **Standalone Xous Enclave (`apps-dabao/humbled-enclave`):** Extracted the `1P*` engine out of `dabao-console` into a dedicated Xous process with swapless SRAM footprint reduced from **`1.54 MB` → `1.17–1.2 MB`** (`apps.uf2`), talking directly to `usb-bao1x` HID, `keystore::Keystore` (RRAM slots `200..264`), and `bao1x-hal-service` hardware TRNG.
2. **Binary 64-Byte USB HID Transport (`HMBL-HID` v1):** Replaced text-line hex framing over USB CDC-ACM (`dabao-console` REPL) with length-prefixed 64-byte HID packets over `RawFidoReport` (`VID=0x1D50`, `PID=0x6197`, `UsagePage=0xF1D0`), plus a hosted-mode TCP HID bridge (`127.0.0.1:6197`) in `usb-bao1x::main_hosted`.
3. **At-Rest RRAM Sealing (`HB02` → `HB03`) & Zero Passphrase Disclosure:** Replaced plaintext compact state (`HB01`) first with a passphrase-derived `PBKDF2-HMAC-SHA256` + `AES-256-GCM` vault (`HB02` + `Opcode::UnlockVault`), and then evolved it to **`HB03`** — wrapping both the Ed25519 seed and `1P*` password under a **hardware-bound 32-byte Keystore KEK (`HMBL_KEK_SLOT = 199`)**. That eliminates `/unlock` prompts after reboot so users **never** disclose their `1P*` passphrase again while still gating every signature behind full `1P*` challenge collapse.
4. **Dual-Transport BLE Bridge (UART2 + ESP32 Sim + Onboarding):** Kept hardware ESP32 BLE GATT connectivity alive alongside USB HID via a dedicated `_humbled-enclave-uart2_` listener thread on Xous UART2 (`PB13`/`PB14`), verified `Ping`, `GetDabaoTelemetry`, and `GetPublicKey` live over BLE GATT ↔ UART2, wired `sim/esp32/runner.py` (`localhost:8080`) into `apps/web2`, and enabled `CompleteOnboarding` over BLE.
5. **Browser Direct Hardware (`WebHID`), CI & Tooling:** Added `WebHidSession` to `apps/web2`, automated RISC-V `apps.uf2` builds + `dabao-emu` E2E tests in GitHub Actions, added `setup-riscv`/`bao-build`/`bao-emu` recipes to `justfile`, and configured Lefthook submodule auto-push + enclave checks.
6. **1P* Security & Accessibility Refinements:** Added exponential failure escalation (`0 → 1 → 3 → 7 → 15 → 28` extra rounds), challenge request timeout escalation, CVD-safe (`cvd_safe`) target placement without palette shrinkage, basic VIBGYOR + Black/White onboarding palette with manual-only direction assignment, live brute-force/Activity Monitor onboarding preview, explicit passphrase selection in `SandboxWorkbench`, and disabled syncing static un-onboarded `~/.ssh/humbled.pub` keys.

### Commit Chronology (`6be46b5` → `8fde864`)

| Repo | Commit | Milestone |
|---|---|---|
| `humbled` | `6be46b5` | Initial Dabao flash tooling & metadata alignment |
| `humbled` | `e41a0af` | Registered `humbled` inside `dabao-console`; hit text-REPL size/truncation/stall limits (superseded by standalone app) |
| `xous-core` | `16870c22e` | Upstream PR `#1033`: bumped `usb-bao1x` main thread stack to `256 KiB` |
| `xous-core` | `217f23e48` | Created `apps-dabao/humbled-enclave`, `HMBLB001` keystore persistence, `dabao-emu` TCP HID bridge, `u32_backend` curve25519 fix |
| `humbled` | `aefe9ad` | `HMBL-HID` framing (`crates/protocol`), `DabaoHidHardware` (`services/signer`), `WebHidSession` (`apps/web2`), Dabao CI & Lefthook |
| `humbled` | `3153883` | `lefthook` `post-commit` submodule auto-push before root push |
| `humbled` | `b511266` | `humbled start` defaults to `--serial auto` (prefers USB HID with CDC-ACM fallback) |
| `xous-core` | `91af77ae4` | Locked `aes-gcm` dependencies in `lib/xous-core/Cargo.lock` |
| `humbled` | `fab66d9` | Implemented `HB02` KDF vault (`services/signer/src/kdf_vault.rs`), `AES-256-GCM` sealing, & SRAM zeroization |
| `humbled` | `f9449d9` | Wired `sim/esp32/runner.py` virtual BLE simulator into `apps/web2` & `ConnectDeviceModal.svelte` |
| `xous-core` | `edb407298` | Added `_humbled-enclave-uart2_` listener thread for ESP32 BLE bridge with thread-local `init_trng` |
| `humbled` | `354369b` | Bumped `lib/xous-core` with UART2 ESP32 BLE listener |
| `xous-core` | `d2df9f377` | Replaced unstable `try_update` with `fetch_update` in kernel/TRNG & wired `HMBLB001` compact RRAM persistence |
| `humbled` | `902878e` | Logged USB HID probe failures instead of silently failing in `services/signer/src/main.rs` |
| `xous-core` | `b4578eb25` | Added `5 ms` inter-packet pacing on multi-packet `u2f_send` HID IN reports (fixed physical silicon `GetPublicKey` timeout) |
| `humbled` | `7fd78b2` | Documented USB HID multi-packet overflow fix & silicon persistence check (`docs/audit/v2/002-*`) |
| `humbled` | `ff064ec` | Added `Opcode::UnlockVault = 28` & `POST /api/unlock` + `/api/admin/login` vault unlock path |
| `humbled` | `b1cb36a` | Enabled onboarding over BLE (`isBleBlocked = false` in `onboarding/+page.svelte`) + audit `001` |
| `humbled` | `a755e7f` | Skipped exporting static `~/.ssh/humbled.pub` for un-onboarded `dabao@humbled-chip` dev keys |
| `humbled` | `bc64dfb`..`aff58ca` | Hardened `SandboxWorkbench.svelte` (explicit passphrase gate, brute-force resistance & throttling charts) |
| `humbled` | `8fde864` | Exponential `1P*` failure escalation, CVD-safe palette checks, and live onboarding monitor (`wasm-enclave` rebuilt) |
| `humbled` + `xous-core` | *(post-`8fde864`)* | Added `GetPublicKey` signing fallback in `apps/agent`, caught `HB02` passphrase-disclosure flaw, upgraded RRAM vault to `HB03` (Keystore KEK slot `199`), removed `/unlock`, flashed `2691/2691` blocks & onboarded silicon |

---

## 1.5. The Human & Hardware Bench Story (What It Actually Took)

Code diffs alone don't capture how brutal migrating a stateful cryptographic enclave onto real, swapless RISC-V silicon actually was:

### 1. The `dabao-console` Trap & The Hackathon Fork in the Road
Early prototypes shoved `SignerService` and `serde_json` directly into `dabao-console` because it offered an instant serial shell (`humbled info`). In isolation, single commands worked — hiding three ticking time bombs: a tiny 16-entry USB CDC console queue that wedged `AppleUSBCDC` on macOS as soon as the web UI sent two requests back-to-back; `~1024`-byte `println!` truncation slicing hex `1P*` challenges in half; and `apps.uf2` bloating to `1.54 MB` on hardware with zero swap memory.

At the hardest point — blocked on persistent RRAM storage vs. a hackathon clock — the team faced an ugly choice: either strip persistence and revert to volatile dev-mode inside `dabao-console`, or rip everything out and build a standalone Xous OS process modeled on [`RailBao`](.ai/references/RailBao/README.md). Checking directly with the Baochip founder confirmed two crucial truths: Dabao's `keystore` is **permissive** across multiple app connections, and uninitialized RRAM app slots safely read back `0`. Persistence wasn't the blocker — `dabao-console` was. Taking the harder `RailBao` path paid off: standalone `humbled-enclave` fits cleanly (`~1.2–1.3 MB`) and owns USB HID directly.

### 2. Blind Bench Debugging Without a UART Adapter
When `humbled-enclave` first booted on physical Baochip silicon, `dabao-emu` in hosted mode passed 100%, yet real hardware hit a brick wall: `humbled-signer --serial hid` simply printed `Timed out waiting for Dabao HID response`. With no dedicated hardware USB-UART adapter on the bench, there was no kernel/log console to see whether the chip had panicked in `Trng::new`, stalled in `Keystore`, or never reached the HID loop — while every firmware test required putting the board into `PROG` mode (often fighting UF2 block mismatches like blocks 51–56 when bootloader timing drifted) and waiting ~34 seconds to flash ~2,660+ blocks.

To see inside silicon, we injected CDC boot breadcrumbs (`step1`–`step7` + `rx u2f pkt`) and probed raw HID opcodes one by one from Python (`hidapi`). That revealed a surgical clue:
- `Ping` (`op=0`, 1 packet) → OK
- `GetVersion` (`op=1`, 4 packets) → OK
- `GetDabaoTelemetry` (`op=18`, 7 packets) → OK
- `GetPublicKey` (`op=4`, 10 packets) → received `seq=0..7` and **died silently before `seq=8`**!

Because `usb-bao1x`'s `FidoTx` interrupt handler fires `u2f.write_report(...).ok()` in a tight loop, bursting >8 HID IN packets outpaced the macOS 1 ms USB poll interval and silently dropped packets `8` and `9`. Adding a `5 ms` inter-packet pace in `humbled-enclave` instantly unlocked physical silicon over USB HID.

### 3. The `HB02` Security Realization: Never Ask for the Passphrase Again (`HB03`)
When `HB02` at-rest AES-256-GCM sealing landed, it seemed like textbook security: encrypt the Ed25519 seed in RRAM with the user's `1P*` passphrase so volatile SRAM boots locked (`VAULT_LOCKED_PASS_REQUIRED`). We even built `Opcode::UnlockVault`, `POST /api/unlock`, and a browser `/unlock` page so `ssh humbled` would prompt for the passphrase after a reboot.

The moment we tested that flow end-to-end, the user caught the contradiction: **a core invariant of `1P*` is that users NEVER enter or disclose their passphrase after onboarding** — authentication is strictly via `1P*` grid directions (`U`/`D`/`L`/`R`/`S`), never plaintext keyboard entry! Requiring a passphrase prompt after every chip reboot undermined the whole protocol.

We immediately redesigned persistence as **`HB03`**: `humbled-enclave` creates and stores a 32-byte hardware-bound wrapping key (KEK) in RRAM Keystore slot `199` (`HMBL_KEK_SLOT`), sealing both the Ed25519 seed and the `1P*` password with AES-256-GCM inside Baochip silicon. On reboot, `humbled-enclave` unseals `HB03` automatically inside silicon SRAM — zero host/browser passphrase entry, while every SSH signature still requires full `1P*` superposition collapse.

### 4. OpenSSH & ESP32 Wire Realities Only Caught End-to-End
- **Why `ssh humbled` rejected valid keys (`Key not found` & `invalid format`):** First, on a sealed Dabao where `ListKeys` returned empty (`[]`), `humbled-agent`'s `ssh-add -L` fell back to `GetPublicKey` while `sign_data()` only searched `ListKeys`, failing with `Key not found`. Second, whenever `~/.ssh/humbled.pub` held a stale `dabao@humbled-chip` dev key instead of the onboarded `enterprise@humbled-chip` key, OpenSSH fell back to reading `~/.ssh/humbled.pub` as a private key and threw `Load key "~/.ssh/humbled.pub": invalid format`. Fixing `sign_data()`'s `GetPublicKey` fallback and skipping `~/.ssh/humbled.pub` writes for un-onboarded dev keys solved both.
- **Role split post-migration:** Even with `1P*` living entirely on the Baochip, **`humbled-agent` remains essential** on the host because stock OpenSSH only speaks Unix socket / Windows Named Pipe, never USB HID or BLE GATT. Meanwhile `humbled-signer` has shrunk into a thin HID/TCP transport relay and simulator host.
- **ESP32 BLE ↔ UART2 & Reset Gotchas:** Flashing the ESP32 failed until `D2` (`GPIO 2`) was physically disconnected from Baochip `PB14` (strapping pin pulled HIGH), and BLE GATT tests initially seemed offline until wires `D4/D2/GND` ↔ `PB13/PB14/GND` were seated and framed with the bridge's 4-byte length prefix — at which point `Ping` (`dabao_online: true`), `GetDabaoTelemetry` (live hardware TRNG/OWC/mesh status), and the exact RRAM-sealed `enterprise@humbled-chip` key all came back over Bluetooth. Similarly, `just bao-reset` (which writes ASCII commands to CDC-ACM) cannot reset standalone `humbled-enclave`; hardware reset must go through `Opcode::ResetEnclave` (`20`) over USB HID.

---

## 2. Architecture: v1 (`dabao-console`) vs. v2 (`humbled-enclave`)

### Comparison Matrix

| Dimension | v1 Prototype (`dabao-console`) | v2 Architecture (`humbled-enclave`) |
|---|---|---|
| **Xous Process Model** | Subcommand (`HumbledCmd`) compiled inside `apps-dabao/dabao-console` alongside shell/REPL, `BioLoader`, LED, touch, & JSON crates | Dedicated standalone Xous process `apps-dabao/humbled-enclave` |
| **Host <-> Chip Transport** | Text lines (`humbled hmbl_rx <hex>`, `humbled hmbl_exec`, `humbled hmbl_tx <offset>`) over USB CDC-ACM (`dabao_serial.rs`) | Binary 64-byte USB HID `RawFidoReport` (`HMBL-HID` v1) via `hidapi` (`dabao_hid.rs`) + WebHID (`transport.ts`), with `--serial auto` CDC-ACM fallback |
| **Hosted Emulation** | Limited console shims; `usb-bao1x` lacked HID TCP forwarding | `cargo xtask dabao-emu` exposes raw 64-byte HID frames over TCP `127.0.0.1:6197` (`HUMBLED_DABAO_EMU`) |
| **Flash / SRAM Image (`apps.uf2`)** | `~1.54 MB` bundled inside `dabao-console` on swapless SRAM | `~1.17–1.20 MB` standalone binary |
| **Persistent State Storage** | Initially volatile `seed: None` in `HumbledCmd::new()`; later compact binary slots | `keystore::Keystore` RRAM slots `199..264` (`HMBL_KEK_SLOT = 199`, `HMBLB001` CRC-32 header + `HB03`/`HB02` AES-256-GCM vault); hosted shim file `.humbled_dabao_emu_rram.bin` |
| **At-Rest Key Material** | Plaintext seed inside compact snapshot (`HB01`) | `HB03` seals both seed & `1P*` password under hardware Keystore KEK (`slot 199`) for seamless boot auto-unseal inside silicon (`HB02` kept for passphrase-locked tests); SRAM wiped on `TriggerTamper` |
| **BLE Bridge (ESP32)** | Shared serial console text injection on UART2 | Dedicated `_humbled-enclave-uart2_` background thread subscribed to `xous-log` / `keyboard_bouncer` + `Sim` HTTP hook in `web2` |
| **Silicon Capabilities Flag** | `hardware_key_protection` was `false` on `target_os = "xous"` | `hardware_key_protection = true` on `target_os = "xous"` (`services/signer/src/lib.rs`) |

### v2 System Topology

```mermaid
flowchart LR
    SSH["Stock OpenSSH\n(ssh / ssh-add / git)"] -->|"IPC Pipe / Unix Socket"| Agent["humbled-agent\n(HTTP bridge :9999)"]
    Web["apps/web2\n(Console / Onboarding)"] -->|"HTTP :44556\n/oauth/device & API"| Agent
    Web -->|"Chrome WebHID\n0x1D50:0x6197 (0xF1D0)"| UsbHw
    Web -->|"Web Bluetooth GATT\n7a540001-...0001"| Esp32["ESP32 BLE Bridge\n(or sim/esp32 :8080)"]

    Agent -->|"HMBL TCP :44555"| Signer["humbled-signer"]
    Signer -->|"auto: USB HID first\nfallback: CDC-ACM"| UsbHw["usb-bao1x\nComposite USB + HID"]
    Signer -->|"HUMBLED_DABAO_EMU\n127.0.0.1:6197"| Emu["usb-bao1x::main_hosted\n(dabao-emu)"]

    Esp32 -->|"UART2 PB13/PB14\n1,000,000 baud"| XousLog["xous-log\nkeyboard_bouncer"]
    XousLog -->|"_humbled-enclave-uart2_\nhex HMBL lines"| Enclave

    UsbHw -->|"RawFidoReport 64B\nHMBL-HID v1"| Enclave["humbled-enclave\nDabaoConsoleEnclave + SignerService"]
    Emu -->|"64B packet IPC"| Enclave

    Enclave <-->|"Slots 199..264\nKEK + HMBLB001 + HB03"| RRAM["keystore::Keystore\n(Baochip RRAM / .humbled_dabao_emu_rram.bin)"]
    Enclave <--"Mix words before\n1P* & vault KDF"--> TRNG["bao1x-hal-service TRNG\n(Thread-local ChaCha/RO)"]
```

---

## 3. Wire, Memory & Storage Specifications

### 3.1 `HMBL-HID` v1 Framing (`crates/protocol/src/hid.rs`)

Because `usb-bao1x` exposes a standard 64-byte Raw FIDO/U2F HID report interface (`RawFidoReport`, `UsagePage = 0xF1D0`), `crates/protocol/src/hid.rs` defines a deterministic chunking layer that works identically across Rust (`hidapi` + `humbled-enclave` + TCP `dabao-emu`) and TypeScript (`apps/web2/src/lib/hid/transport.ts`):

- **USB Identifiers:** `BAOCHIP_DABAO_VID = 0x1D50`, `BAOCHIP_DABAO_PID = 0x6197`, `BAOCHIP_HID_USAGE_PAGE = 0xF1D0`, `HID_PACKET_SIZE = 64`.
- **Envelope Constants:** `HMBL_HID_CHANNEL = [0x48, 0x4D]` (`"HM"`), `HMBL_HID_TAG = 0x05`.
- **Packet Types:**
  - **Initial packet (`seq == 0`, 9-byte header, up to 55 payload bytes):**
    - Bytes `0..2`: `HMBL_HID_CHANNEL` (`0x48, 0x4D`)
    - Byte `2`: `HMBL_HID_TAG` (`0x05`)
    - Bytes `3..5`: `seq` (`0x0000` big-endian)
    - Bytes `5..9`: `total_len` (`u32` big-endian; max `MAX_HID_FRAME_LEN = HEADER_LEN + MAX_PAYLOAD_LEN = 65550`)
    - Bytes `9..64`: First chunk (up to `HID_INIT_DATA_LEN = 55` bytes), zero-padded to 64 bytes.
  - **Continuation packet (`seq >= 1`, 5-byte header, up to 59 payload bytes):**
    - Bytes `0..2`: `HMBL_HID_CHANNEL` (`0x48, 0x4D`)
    - Byte `2`: `HMBL_HID_TAG` (`0x05`)
    - Bytes `3..5`: `seq` (`u16` big-endian sequence number)
    - Bytes `5..64`: Continuation slice (up to `HID_CONT_DATA_LEN = 59` bytes), zero-padded to 64 bytes.
- **Note on OS Report IDs:** On Windows/macOS `hidapi` writes require a leading `0x00` HID Report ID byte (`65` bytes passed to `hid_write`), whereas `RawFidoReport` on Xous and raw TCP `dabao-emu` exchange exact `64`-byte reports. `services/signer/src/dabao_hid.rs` and `apps/web2/src/lib/hid/transport.ts` handle this adaptation transparently.

### 3.2 `HMBLB001` RRAM Persistence Layout (`keystore_store.rs`)

Implemented in `lib/xous-core/apps-dabao/humbled-enclave/src/keystore_store.rs`:

- **Slot Allocation:**
  - `HMBL_HEADER_SLOT = 200` (32-byte key slot)
  - `HMBL_DATA_BASE_SLOT = 201`
  - `HMBL_MAX_DATA_SLOTS = 64` (slots `201..264`, `2048` bytes max capacity, `HMBL_MAX_STATE_LEN = 2048`)
  - Safely inside `APPLICATION` app-key namespace (`384..1920`) and clear of Baochip `bio` slots `0..123`.
- **Header Slot Format (32 bytes at slot `200`):**
  - `0..8`: Magic `b"HMBLB001"`
  - `8..10`: Payload byte length (`u16` little-endian)
  - `10..14`: IEEE CRC-32 checksum over exact payload bytes (`u32` little-endian)
  - `14..32`: Zero padding
- **Hosted-Mode Persistence Shim:** Because `keystore` built with `hosted-baosec` does not emulate hardware `read_app_key`/`write_app_key` slots, `keystore_store.rs` persists the exact same binary blob to a local file `.humbled_dabao_emu_rram.bin` under `#[cfg(not(target_os = "xous"))]`, keeping `dabao-emu` restart persistence identical in behavior to RRAM.

### 3.3 `HB02` KDF Vault, Encryption & SRAM Zeroization (`kdf_vault.rs` & `xous_enclave.rs`)

Before commit `fab66d9`, compact snapshots (`HB01`) wrote the 32-byte Ed25519 signing seed in the clear inside RRAM slots. v2 introduces `HB02` (`services/signer/src/kdf_vault.rs`, `services/signer/src/xous_enclave.rs`):

- **Key Derivation & Integrity:**
  - `VAULT_KDF_ITERATIONS = 10_000` (`PBKDF2-HMAC-SHA256` over `(passphrase, chip_unique_salt)` yielding a 32-byte `master_key`).
  - `HKDF-SHA256(master_key, info = b"HUMBLED-RRAM-WRAP-V1")` → 32-byte `aes_wrap_key`.
  - `HKDF-SHA256(master_key, info = b"HUMBLED-PW-CHECK-V1")` → `pw_verifier: [u8; 32]` checked with constant-time comparison (`subtle::ConstantTimeEq`).
- **Authenticated Encryption:**
  - `AES-256-GCM` with 12-byte TRNG-derived nonce and domain-separation `AAD = b"HB02-SEED-V1"`.
  - `SealedSeedVault` stores `{ salt: [u8; 16], nonce: [u8; 12], pw_verifier: [u8; 32], ciphertext_and_tag: [u8; 48] }` (zeroized on `Drop`).
  - Plaintext Ed25519 seed (`32` bytes) and passphrase never appear in `HB02` RRAM snapshots.
- **Volatile SRAM Semantics:**
  - Booting/restoring from an `HB02` snapshot initializes `DabaoConsoleEnclave` with `volatile_locked = true` and **empty `keys`** in volatile SRAM, caching only non-secret `(public_key_bytes, key_comment)` so `Opcode::GetPublicKey` (`4`) remains responsive without decrypting private keys.
  - Unauthenticated `Opcode::Sign` (`5`) while locked returns `VAULT_LOCKED_PASS_REQUIRED`.
  - Un-onboarded dev mode auto-unlocks with default `"ha"` on `BeginSigningRequest`; once onboarded, unlocking requires calling `Opcode::UnlockVault` (`28`) with `UnlockVaultPayload { password }` (exposed by the host bridge as `POST /api/unlock` and wired into `POST /api/admin/login`).
  - Calling `lock_vault()` or `Opcode::TriggerTamper` (`19`) overwrites all key bytes in volatile SRAM, clears active sessions/password buffers, and zeroizes `sealed_vault` + `chip_unique_salt`.

---

## 4. Layer-by-Layer Changes

| Crate / Path | Key Additions & Modifications |
|---|---|
| `crates/protocol` | Added `crates/protocol/src/hid.rs` (`encode_hid_packets`, `HidFrameAssembler`, `HidFrameError`, `VID`/`PID` constants); added `Opcode::UnlockVault = 28` & `UnlockVaultPayload`; added `cvd_safe: Option<bool>` / `bool` to `AuthPolicyInfo`, `UpdateAuthPolicyPayload`, `CompleteOnboardingPayload`; added `is_cvd_confusable()` and `generate_multip_challenge_with_decoy_and_cvd()` in `crates/protocol/src/lib.rs`; updated `is_valid_palette_key()` to accept `black`, `white`, and `navy`. |
| `services/signer` | Added `dabao_hid.rs` (`DabaoHidHardware` supporting `HidBackend::Usb` and `HidBackend::Tcp` + `test_hosted_dabao_emu_hid_roundtrip`); added `kdf_vault.rs`; extended `xous_enclave.rs` with `dispatch_raw_hmbl()`, `HB02` serialization, `lock_vault()`, `unlock_vault()`; gated `hidapi` behind default feature `host-hid` in `Cargo.toml`; set `hardware_key_protection = true` for `target_os = "xous"` in `lib.rs`; switched `throttling.rs` `record_failure_with_cap()` to exponential failure scaling (`0 → 1 → 3 → 7 → 15 → 28`) and escalated expired `Challenging` sessions on challenge request timeouts; logged HID probe errors in `main.rs`. |
| `firmware/bao-xous` | Disabled default features on `humbled-signer` (`default-features = false`) to avoid pulling `hidapi` into `no_std`/Xous targets; re-exported `encode_hid_packets`, `HidFrameAssembler`, `HidFrameError`, `HID_PACKET_SIZE` and implemented `dispatch_hmbl_bytes()`. |
| `lib/xous-core` (`dev` branch) | Added `apps-dabao/humbled-enclave` (`src/main.rs` with USB HID loop + 5ms IN pacing + `_humbled-enclave-uart2_` BLE listener + `src/keystore_store.rs`); added TCP HID bridge (`127.0.0.1:6197`) & `LinkStatus` `Scalar5` fix in `services/usb-bao1x/src/main_hosted.rs`; fixed `setup_curve25519_backend` (`u32_backend` on `bao1x`) and hosted compiler gating in `xtask`; replaced unstable `try_update` with `fetch_update` in `kernel/src/arch/riscv/irq.rs` & `services/bao1x-hal-service/src/trng/dabao.rs`; picked up upstream USB stack increase (`16870c22e`, `256 * 1024`). |
| `apps/agent` | Updated `apps/agent/src/bin/humbled.rs` (`humbled start`) to pass `--serial hid` when `HUMBLED_DABAO_EMU` is set and `--serial auto` on physical Dabao detection (HID first, CDC-ACM fallback); wired `POST /api/unlock`, `POST /api/admin/login`, and `cvd_safe` forwarding in `http_bridge.rs`; stopped writing `~/.ssh/humbled.pub` for un-onboarded `dabao@humbled-chip` dev keys (`apps/agent/src/main.rs`). |
| `apps/web2` | Added `apps/web2/src/lib/hid/transport.ts` (`WebHidSession` + `connectPhysicalWebHid`); wired `connectVirtualBleSimulator` (`http://localhost:8080`) into `apps/web2/src/lib/ble/transport.ts`, `device.svelte.ts`, and `ConnectDeviceModal.svelte` (`WebHID` & `BLE Sim` buttons); removed `isBleBlocked` gate on `routes/onboarding/+page.svelte` & added live Activity Monitor / brute-force resistance preview + non-disclosure notice + manual-only Step 2 direction assignment; updated `palette.svelte.ts` (basic VIBGYOR + Black/White, removed separate `Dark` tab, added `isDarkHex`/`contrastTextHex`, CVD conflict detection); added `#FFFFFF` cell stroke contrast in `ChallengeGrid.svelte`; added explicit passphrase gate & exponential brute-force resistance visualization to `SandboxWorkbench.svelte`; rebuilt `crates/wasm-enclave` (`humbled_wasm_enclave_bg.wasm`). |
| Build, Hooks & CI | Added `.github/workflows/build-dabao-xous.yml` (`build-dabao-uf2` & `test-dabao-emu`); added `setup-riscv`, `bao-build`, `bao-emu` recipes to `justfile`; added `dabao-enclave-check`, `dabao-firmware-check`, and `autopush-submodules` to `lefthook.yml`. |

---

## 5. Complete Incident, Bug & Root-Cause Log

Every bug and architectural failure encountered during the v2 migration is recorded below so future firmware/host changes never regress them.

### A. `dabao-console` REPL & USB CDC-ACM Failures

1. **16-Entry Console Input Queue Stall (`AppleUSBCDC` Hang)**
   - *Symptom:* Running `GET /api/info` + `GET /api/onboarding` back-to-back (`GetVersion`, `GetPublicKey`, `GetCapabilities`, `GetAuthPolicy`) stalled the host serial port (`Timed out waiting for Dabao response to humbled hmbl_clear (buffer: )`), blocking even `O_NONBLOCK` `open()` on macOS `AppleUSBCDC`.
   - *Root Cause:* `dabao-console` receives USB CDC-ACM characters via `usb-bao1x::serial_console_input_injection`, which feeds a tiny 16-entry console queue shared with debug printing.
   - *Fix:* Abandoned the text shell for host RPCs and migrated to binary 64-byte USB HID in standalone `humbled-enclave`.

2. **`~1024`-Byte `println!` Line Truncation & Partial-Line `acc.lines()` Parsing**
   - *Symptom:* Large responses (`GetPublicKey`, `ListKeys`, `CompleteOnboarding`, `GetChallenge`) truncated mid-hex, failing with `Invalid HUMBLED_HMBL response hex from Dabao: Odd number of digits` or premature `HUMBLED_ERR` matching.
   - *Root Cause:* Xous `log-server` / `println!("{}\r", res)` in `dabao-console/src/repl.rs` truncates single output lines around ~1024 bytes; additionally, host/ESP32 readers using `acc.lines()` matched partial lines before `\n` arrived.
   - *Fix:* Short-term chunking protocol (`MAX_INLINE_HMBL_HEX = 512` → `HUMBLED_HMBL_CHUNKED:<len>` + `hmbl_tx <offset>` in `xous_enclave.rs`, `dabao_serial.rs`, `esp32-ble-bridge/src/main.cpp`) + `\n`-terminated framing; eliminated altogether on USB via binary `HMBL-HID`.

3. **Swapless On-Chip SRAM Exhaustion (`apps.uf2` `1.54 MB`)**
   - *Symptom:* Unlike `baosec`, Baochip `dabao` runs Xous without off-chip swap. Compiling `SignerService` + `serde_json` state snapshots + `dabao-console`'s `BioLoader`/`ws2812`/`touch`/`aes_cmd` swelled `apps.uf2` to `1.54 MB` on shared SRAM.
   - *Fix:* Standalone `humbled-enclave` + compact binary `HB01`/`HB02` persistence shrank `apps.uf2` cleanly to `1.17–1.20 MB`.

4. **Ephemeral `HumbledCmd::new()` Seed Loss on Reboot**
   - *Symptom:* Early `dabao-console` integration initialized `seed: None` in RAM without RRAM persistence, regenerating identity on every power cycle.
   - *Fix:* Implemented `HMBLB001` RRAM slot persistence (`200..264`) in both `dabao-console/src/cmds/humbled.rs` (`d2df9f377`) and standalone `apps-dabao/humbled-enclave/src/keystore_store.rs` (`217f23e48`).

### B. `xous-core` Kernel, HAL, Build & Dependency Failures

5. **Incorrect Relative Path to `firmware/bao-xous` (`../../../` vs `../../../../`)**
   - *Symptom:* Cargo failed to resolve `humbled-bao-xous` from `lib/xous-core/apps-dabao/*`.
   - *Fix:* Corrected dependency path depth to 4 parent levels (`../../../../firmware/bao-xous`).

6. **Duplicate Native `hidapi` Link Conflict (`links = "hidapi"`)**
   - *Symptom:* Building `lib/xous-core` failed Cargo resolution because `humbled-signer` pulled `hidapi = "^2.6"` while `xous-core/apps/vault/tools/vaultbackup-rs` pulled `hidapi = "^1.4.1"`, violating Cargo's single native `links` rule (and `hidapi` cannot build inside `riscv32imac-unknown-xous-elf` anyway).
   - *Fix:* Gated `hidapi` behind default feature `host-hid` in `services/signer/Cargo.toml` and disabled default features (`default-features = false`) for `humbled-signer` in `firmware/bao-xous/Cargo.toml`.

7. **`curve25519` Backend Mismatch (`u32e_backend` on `bao1x`)**
   - *Symptom:* Building `riscv32imac-unknown-xous-elf` failed referencing `utra::engine`, which only exists on Precursor, not `bao1x`.
   - *Root Cause:* `xous-core/.cargo/config.toml` and `xtask/src/main.rs` (`setup_curve25519_backend`) defaulted all `riscv32` Xous builds to `u32e_backend`.
   - *Fix:* Updated `xtask` and `.cargo/config.toml` (`217f23e48`) to select `u32_backend` whenever targeting `dabao` / `baosec` / `baosor` / `bao1x`.

8. **Unstable `Atomic::try_update` Compilation Failure**
   - *Symptom:* `kernel/src/arch/riscv/irq.rs` and `services/bao1x-hal-service/src/trng/dabao.rs` failed to compile on stable Rust toolchains because `.try_update(...)` was unstable.
   - *Fix:* Switched both call sites to stable `.fetch_update(...)` (`d2df9f377`).

9. **Shallow Submodule Clone `SemVer::from_git: no major version`**
   - *Symptom:* `xous-sign-image` aborted on CI/fresh clones lacking git tags inside `lib/xous-core`.
   - *Fix:* Added annotated tag `v0.10.0` provisioning in both `just setup-riscv` and `.github/workflows/build-dabao-xous.yml`.

10. **Hosted Build Requiring RISC-V Cross-Compiler (`xtask/src/builder.rs`)**
    - *Symptom:* Running `cargo xtask dabao-emu` aborted when `riscv32imac-unknown-xous-elf` wasn't installed, even though hosted mode compiles natively.
    - *Fix:* Gated `ensure_compiler()` and `ensure_kernel_compiler()` on `self.target.is_some()` in `xtask/src/builder.rs` (`217f23e48`).

11. **USB Process Stack Exhaustion (Upstream `#1033` / `16870c22e`)**
    - *Symptom:* Expanded USB descriptors/buffers risked stack faults in `services/usb-bao1x`.
    - *Fix:* Merged upstream `betrusted-io:dev` (`ce446e12b`), spawning `main_hw` in `services/usb-bao1x/src/main.rs` with explicit `256 * 1024` byte stack.

### C. Hosted Mode (`dabao-emu`) Emulation Failures

12. **Missing `emoji_glyph` in `bao1x-emu` (`blitstr2` / `ux-api`)**
    - *Symptom:* Hosted `bao1x-emu` and `lefthook` checks failed due to missing `ux-api/hosted-baosec` feature and `modals` package resolution.
    - *Fix:* Added `hosted-baosec` feature wiring in `services/bao1x-emu/Cargo.toml` (`217f23e48`) and updated `lefthook.yml` `dabao-enclave-check` to pass `-p humbled-enclave -p modals`.

13. **`LinkStatus` `Scalar5` Panic / Spin & Missing Hosted HID Transport**
    - *Symptom:* `usb_dev.status()` in hosted mode called `LinkStatus`, but `usb-bao1x/src/main_hosted.rs` returned `Scalar1(0)` (`Default`), causing `Scalar5` expectation failure or an infinite wait for `UsbDeviceState::Configured`; furthermore `u2f_wait_incoming`/`u2f_send` had no host-visible socket.
    - *Fix:* Changed `LinkStatus` response in `main_hosted.rs` to `Scalar5(0, UsbDeviceState::Configured as usize /* 2 */, 0, 0, 0)` and added a TCP 64-byte HID bridge on `127.0.0.1:6197` (`HUMBLED_DABAO_EMU_PORT`) (`217f23e48`).

14. **Silent USB HID Probe Failures in `humbled-signer`**
    - *Symptom:* When `--serial auto` failed to open HID (e.g., macOS permissions or busy endpoint), `main.rs` fell back silently without printing why HID failed.
    - *Fix:* Logged `[WARN] USB HID probe failed: {e}` explicitly in `services/signer/src/main.rs` (`902878e`).

### D. Physical Silicon Bring-Up & USB HID Overflow

15. **WebUI Misclassifying Real Dabao as Simulator (`hardware_key_protection = false`)**
    - *Symptom:* Early Xous builds reported `hardware_key_protection: false` inside `GetCapabilities` (`services/signer/src/lib.rs`), causing `apps/web2` to reject physical Dabao with `sawSimulatorOnly = true`.
    - *Fix:* Updated `hardware_key_protection` on `target_os = "xous"` to `true`.

16. **Multi-Packet USB HID IN Report Overflow (`GetPublicKey` Timed Out After `seq=7`)**
    - *Symptom:* On physical Dabao silicon, small replies succeeded (`Ping` = 1 pkt, `GetVersion` = 4 pkts / 206 B, `GetDabaoTelemetry` = 7 pkts / 390 B), while **`GetPublicKey` (`562` bytes = `10` packets) and larger `1P*` replies consistently stalled/timed out on `hid_read` after packet 7 (`seq=0..7`)**.
    - *Root Cause:* In `lib/xous-core/services/usb-bao1x/src/hw.rs`, the USB interrupt handler transmits HID IN reports via `u2f.write_report(&u2f_msg).ok()` into an 8-packet EP FIFO/buffer and **silently discards `WouldBusy` errors** when burst-fed faster than USB 1 ms IN polling can drain them.
    - *Fix:* Added `timer.sleep_ms(5)` pacing between multi-packet (`idx > 0`) `usb_dev.u2f_send(out)` calls in `apps-dabao/humbled-enclave/src/main.rs` (`b4578eb25`), guaranteeing host polling drains the USB FIFO without drops.
    - *Verified Hardware Outcome (recorded in `docs/audit/v2/002-usb-hid-multipacket-overflow-and-rram-persistence.md`):* Flashed `2659/2659` blocks onto Dabao silicon (`SHA256:xzxj3r...`), completed `CompleteOnboarding` (`SHA256:7lXT/T...`), hardware `RESET` pin asserted, and `GetPublicKey` over USB HID after reboot returned the exact persisted onboarded key (`SHA256:7lXT/T...`).

17. **`bao1x_hal_service::trng::Trng` is `!Sync` Across Threads**
    - *Symptom:* Adding the background `_humbled-enclave-uart2_` BLE listener thread initially failed to compile if sharing a single `Trng` handle across threads because `Trng` contains `RefCell<ChaCha8Rng>`.
    - *Fix:* Each thread (`main` and `spawn_uart2_ble_listener`) initializes its own `init_trng(&xns)` instance locally (`edb407298`).

### E. ESP32 BLE Bridge, UART2 Coexistence & Web Transport Issues

18. **Xous `udma_uart_2` Ownership & `0x00` Byte Filtering (`xous-log`)**
    - *Symptom:* `humbled-enclave` could not claim raw `udma_uart_2` (`PB13`/`PB14` @ `1,000,000` baud) directly because `services/xous-log` already owns `udma_uart_2`, drops `0x00` bytes in `uart_handler`, echoes input, and forwards UART2 RX bytes through `keyboard_bouncer`.
    - *Fix:* Rather than fighting `xous-log`, `spawn_uart2_ble_listener` registers `_humbled-enclave-uart2_` with `bao1x_api::keyboard::Keyboard`, reads ASCII hex-framed `humbled hmbl_*` lines delivered via `keyboard_bouncer`, executes them against the shared `Arc<Mutex<DabaoConsoleEnclave>>`, writes `HUMBLED_HMBL:*` / `HUMBLED_HMBL_CHUNKED:*` back out over UART2, and persists dirty state to `Keystore` (`edb407298`).

19. **ESP32 GPIO 2 (`D2`) Boot-Strapping Conflict with Dabao `PB14`**
    - *Symptom:* `esptool` firmware flashing on ESP32 fails whenever Dabao is powered/connected to ESP32 `D2` (`GPIO 2`) because Baochip `PB14` (UART2 RX/idle) holds the line HIGH (`3.3V`), interfering with ESP32 bootloader strapping.
    - *Mitigation:* Disconnect Dabao `PB14` <-> ESP32 `D2` while flashing ESP32 (`just deploy-esp32`), reconnect afterward for runtime BLE-over-UART2.

20. **BLE Onboarding Block, `dabao_online` Ping Check & Virtual BLE Wiring**
    - *Symptom:* `apps/web2/src/routes/onboarding/+page.svelte` hardcoded `isBleBlocked = (mode === 'ble')`; `connectPhysicalBleBridge()` rejected pings missing `resp.json.ok` even though firmware returns `status === 0`; and `connectVirtualBleSimulator()` returned stubbed errors rather than dispatching real `HMBL` frames to `sim/esp32/runner.py`.
    - *Fix:* Set `isBleBlocked = false` (`b1cb36a`), checked `resp.status !== 0` cleanly, and implemented `simPing`, `simGetVersion`, `simGetPublicKey`, `simGetTelemetry`, and full `1P*` session calls against `http://localhost:8080` wired into `BLE Sim` in `ConnectDeviceModal.svelte` (`f9449d9`).

### F. Security, Agent & UX Fixes

21. **Exporting Un-Onboarded `dabao@humbled-chip` Dev Keys to `~/.ssh/humbled.pub`**
    - *Symptom:* Booting `humbled start` against a fresh/un-onboarded chip automatically overwrote `~/.ssh/humbled.pub` with the default dev identity.
    - *Fix:* Skipped exporting `~/.ssh/humbled.pub` whenever key comment equals `"dabao@humbled-chip"` (`a755e7f`).

22. **`SandboxWorkbench` Auto-Triggering Challenge & Lacking Escalation/CVD Controls**
    - *Symptom:* Visiting the sandbox immediately started a session with an implicit sample passphrase without user opt-in, didn't clearly model 1P* throttling + exponential escalation (`0 → 1 → 3 → 7 → 15 → 28` so even a 1-char password hits the 30-round ceiling within 5 failures) or challenge request timeout escalation, and lacked CVD-safe bucket filtering.
    - *Fix:* Required explicit passphrase selection (`bc64dfb`), added brute-force & exponential escalation visualizations (`12c7472`..`aff58ca`), added challenge timeout escalation in `services/signer/src/lib.rs`, and implemented `cvd_safe` challenge filtering + onboarding live Activity Monitor & password-length non-disclosure notice.

23. **`Black`, `White`, and `Navy` Rejected by `is_valid_palette_key` During WASM Onboarding**
    - *Symptom:* Selecting `Black` or `White` in Onboarding Step 1 (`Rainbow` or `Color Blind Safe`) failed on Step 4 `"Mint SSH Key & Seal Device →"` with `Invalid payload: Unsupported 1P* legend color 'black'` / `'white'`.
    - *Root Cause:* `crates/protocol/src/lib.rs` `is_valid_palette_key()` only validated keys inside `ALL_1P_STAR_COLORS` (16 hues) or `custom_*`, rejecting `black`, `white`, and `navy`.
    - *Fix:* Updated `is_valid_palette_key()` to accept `"black" | "white" | "navy"`, rebuilt `apps/web2/src/lib/wasm` via `wasm-pack`, and verified all unit tests (`humbled-protocol`, `humbled-signer`, `humbled-wasm-enclave`).

24. **Onboarding UI/UX & Accessibility Contradictions Caught During E2E Browser Testing**
    - *Symptoms:*
      1. `COLOR_CATEGORIES.cvdSafe` included both `yellow` and `orange`, triggering a `Confusable active colors selected (orange ↔ yellow)` warning inside the CVD-safe tab itself.
      2. Step 1's Color-Blind-Safe banner used `dark:text-emerald-100` inside the light `#f8fafc` canvas, rendering pale unreadable text in dark-theme browsers.
      3. `#FFFFFF` (`White`) cells in `ChallengeGrid.svelte` and `White` badges in Step 2 blended into the light `#f8fafc` background; dark colors lacked automatic light/dark foreground luminance handling; and Step 4 still referenced a `12-hue` grid instead of `{ALL_COLOR_KEYS.length}`.
      4. Step 2 defaulted/auto-filled direction mappings and included a `Shuffle Directions` button instead of requiring manual user assignment.
    - *Fixes:*
      1. Removed `orange` from `COLOR_CATEGORIES.cvdSafe` (`yellow`, `blue`, `teal`, `black`, `white`, `sky`, `pink`) and preserved the full 16+ color challenge grid via `generate_multip_challenge_from_pool_with_cvd`.
      2. Switched the Step 1 CVD banner to explicit light-canvas high-contrast classes (`bg-emerald-50 text-emerald-950 border-emerald-300`).
      3. Added `#94A3B8` stroke / `rgba(241, 245, 249, 0.9)` fill for `#FFFFFF` cells in `ChallengeGrid.svelte`, `border-black/15` on Step 2 pills, `isDarkHex` / `contrastTextHex` contrast calculation in `palette.svelte.ts`, and synced Step 4's hue count to `{ALL_COLOR_KEYS.length}`.
      4. Cleared default/auto-filled directions in `palette.svelte.ts`, removed `Shuffle Directions`, and gated Step 2's `Next Step →` button on manual assignment of all 4 unique cardinal directions.

25. **`HB02` Passphrase Lock Contradicting `1P*` Non-Disclosure (`HB03` Upgrade):**
    - *Symptom:* Rebooting an onboarded Baochip left `HB02` sealed (`volatile_locked = true`), rejecting `ssh humbled` with `VAULT_LOCKED_PASS_REQUIRED`. Even after adding `Opcode::UnlockVault` (`28`) and a `/unlock` web prompt (`POST /api/unlock`), forcing users to type their plaintext `1P*` passphrase into a form after every reboot violated `1P*`'s core non-disclosure guarantee.
    - *Fix:* Upgraded RRAM serialization to **`HB03`** (`export_compact_state_with_kek` / `from_compact_state_with_kek`), storing a 32-byte TRNG-derived Keystore KEK in RRAM slot `199` (`HMBL_KEK_SLOT`) and auto-unsealing both the Ed25519 seed and `1P*` password inside silicon SRAM on boot (`volatile_locked = false` unless tampered). Removed `/unlock` from `apps/agent` and `apps/web2`.

26. **OpenSSH `ssh humbled` Rejections (`Key not found` & `~/.ssh/humbled.pub: invalid format`):**
    - *Symptom:* `ssh-add -L` displayed `enterprise@humbled-chip` via `GetPublicKey`, yet `ssh humbled` failed with `sign_and_send_pubkey: signing failed ... agent refused operation` (`Key not found`) or `Load key "~/.ssh/humbled.pub": invalid format`.
    - *Root Cause:* `apps/agent/src/lib.rs` `sign_data()` only searched `ListKeys` (empty when sealed) without falling back to `GetPublicKey`; separately, a stale un-onboarded `dabao@humbled-chip` key in `~/.ssh/humbled.pub` caused OpenSSH to parse `.pub` as a private key when it mismatched the agent.
    - *Fix:* Added `Opcode::GetPublicKey` fallback to `sign_data()` in `apps/agent/src/lib.rs` and skipped writing `dabao@humbled-chip` to `~/.ssh/humbled.pub`.

---

## 6. Build, Emulation, Flash & Verification Reference

### Developer Tooling (`justfile` & `lefthook.yml`)

| Command | Purpose |
|---|---|
| `just setup-riscv` | Runs `cargo xtask install-toolkit`, creates `v0.10.0` tag in `lib/xous-core` if missing, adds `wasm32-unknown-unknown` |
| `just bao-build` | Compiles signed `loader.uf2`, `xous.uf2`, and `apps.uf2` (`humbled-enclave`) in `lib/xous-core` |
| `just bao-emu` | Boots Xous hosted mode (`dabao-emu`) with HID TCP bridge on `127.0.0.1:6197` |
| `just bao-deploy` | Flashes UF2 images to Dabao over USB-C bootloader (preserves Slot 3 `dev.key`) |
| `just deploy-esp32` | Builds & flashes `firmware/esp32-ble-bridge` (disconnect `D2`/`PB14` while flashing) |
| `python sim/esp32/runner.py --port 8080 --signer 127.0.0.1:44555` | Starts ESP32 SPIFFS + Virtual BLE GATT HTTP simulator for `apps/web2` `BLE Sim` |
| `HUMBLED_DABAO_EMU=127.0.0.1:6197 cargo test -p humbled-signer test_hosted_dabao_emu_hid_roundtrip -- --nocapture` | End-to-end `HMBL-HID` 1P* test against live `dabao-emu` |

### Automated Checks (CI & Git Hooks)

- **GitHub Actions (`.github/workflows/build-dabao-xous.yml`):**
  1. `build-dabao-uf2`: Installs toolkit, ensures SemVer tag, builds `loader.uf2` + `xous.uf2` + `apps.uf2` (`humbled-enclave`), uploads firmware artifacts.
  2. `test-dabao-emu`: Installs `libudev-dev`/`libusb-1.0-0-dev`, boots `dabao-emu` in background until `127.0.0.1:6197` listens, and runs `test_hosted_dabao_emu_hid_roundtrip`.
- **Lefthook (`lefthook.yml`):**
  - `pre-commit`: `cargo-fmt`, `cargo-clippy`, `dabao-enclave-check` (`cargo check ... --features hosted-baosec -p humbled-enclave -p modals && cargo test -p humbled-bao-xous`), plus `apps/web2` & `apps/landing` check/build.
  - `post-commit`: `autopush-submodules` pushes checked-out submodule branch (e.g., `lib/xous-core` `dev`) **before** `autopush` pushes root `HEAD`, preventing dangling submodule SHA references on `main`.
  - `pre-push`: `cargo test --workspace` + `dabao-firmware-check` (`--target riscv32imac-unknown-xous-elf --features "board-dabao,bao1x,utralib/bao1x" -p humbled-enclave`).

### Current Verification Status & Remaining Bench Checks

- **Verified Passing on Silicon & Emulators:**
  - `dabao-emu` hosted-mode `HMBL-HID` round-trip (`127.0.0.1:6197`) and `.humbled_dabao_emu_rram.bin` persistence.
  - Physical Dabao silicon (`0x1D50:0x6197`) USB HID: multi-packet `GetPublicKey`, `GetDabaoTelemetry`, `ResetEnclave` (`op=20`), `CompleteOnboarding`, hardware `RESET` RRAM persistence (`HMBLB001` slots `200..264`), `HB03` firmware flash (`2691/2691` blocks) + onboarding (`SHA256:0VsfNC...`), and `ssh-add -l` / `ssh humbled` server key acceptance.
  - Physical **ESP32 BLE GATT (`Humbled-ESP32-BLE`) ↔ Baochip Dabao UART2 (`PB13`/`PB14`)**: live `Ping` (`dabao_online: true`), `GetDabaoTelemetry`, and `GetPublicKey` returning the RRAM-sealed identity over Bluetooth.
  - All 41 `humbled-signer` unit tests (including `test_hb03_auto_unseal_without_passphrase_disclosure`), `cargo check -p humbled-agent`, `just web-check`, and `just web-build`.
- **Remaining Physical Bench / Post-Reset Checks (see `TODO.md`):**
  - Tap physical `RESET` on the `HB03`-onboarded Baochip and complete full interactive `ssh humbled` → `/oauth/device?code=...` → `1P*` visual approval → shell login end-to-end (confirming zero passphrase prompt post-reboot).
  - Chrome **WebHID** (`apps/web2`) direct browser pairing on silicon without `humbled-agent`.
  - Full multi-round `CompleteOnboarding` + `1P*` signing end-to-end over **ESP32 BLE ↔ UART2** in `apps/web2`.
