# Lab Report EXP-002: Physical Baochip Dabao USB Signing & Native OpenSSH E2E

**Date:** 2026-11-28 to 2026-11-30  
**Hardware:** Baochip Dabao (`/dev/cu.usbmodemZN1ZB03`)  
**Host:** macOS (stock OpenSSH client, `humbled-signer`, `apps/web/server.py`, `humbled-agent`)

---

## 1. Aim
Authenticate a stock OpenSSH session (`ssh humbled`) using real Ed25519 signatures generated on physical Baochip-1x silicon over USB CDC-ACM, with the `web2` visual challenge UI hosted locally on macOS.

## 2. Hypothesis
1. `humbled-signer --hardware` will auto-detect `/dev/cu.usbmodemZN1ZB03`, query `humbled info`, and route `Opcode::Sign` to `humbled data` + `humbled sign` on physical silicon.
2. `humbled-agent` on `/tmp/humbled-ssh-agent.sock` will print the challenge URL to the caller's controlling TTY and open macOS's default browser (`open`).
3. Developer `Slot 3` (`dev.key`) remains intact as long as `lockdown` / slot revocation eFuses are never triggered.

## 3. Apparatus & Setup
- `services/signer/src/dabao_serial.rs` (`1,000,000` baud 8N1, 8-byte chunk pacing with `3ms` delay)
- `apps/web/server.py --port 44556 --signer 127.0.0.1:44555 --client web2`
- `apps/agent` (`LOCAL_PEERPID` TTY resolution + `open` browser launch)
- Automated hardware suite: `tests/hardware/test_physical_dabao.py`

## 4. Procedure
1. Verified `audit` in `boot1`: confirmed `Next stage: key 3/3 (dev ) -> 60060000` (`key3: enabled`).
2. Added `#[cfg(feature = "hardware")]` guards in `services/signer/src/lib.rs` to compile out `DABAO_STATIC_SEED` (`HMB-2026-013`).
3. Executed `ssh -o BatchMode=yes humbled "echo REAL_SILICON_SSH_OK && whoami && id"`, solved the `'K'` quadrant challenge (`green -> D`), and checked `/api/telemetry` + `/api/admin/events`.
4. Executed `uv run --with pyserial --with asyncssh python3 tests/hardware/test_physical_dabao.py` (happy path, wrong-direction fail-closed path, telemetry, tamper lockdown, and enclave reset).

## 5. Observation
- Port `9999` was occupied by an existing local SSH tunnel, so hosting `web2` on `44556` and signer on `44555` avoided collisions.
- `humbled-signer --hardware` attached to `/dev/cu.usbmodemZN1ZB03` (`OWC Counter: 1`, `Fingerprint: SHA256:bT5+L9uKbDUZSYOoTt3wubfeQz4eGfqPY9xFnClUu5U`).
- During `ssh humbled`, the terminal displayed:
  `==> http://127.0.0.1:44556/?session=sess-30d58ae7`
- After submitting `D`, remote SSH exited `0`:
  ```text
  REAL_SILICON_SSH_OK
  humbled-test
  uid=1029(humbled-test) gid=1030(humbled-test) groups=1030(humbled-test)
  ```
- Event log recorded `[REAL HARDWARE EVENT] DABAO_SILICON_SIGN` (`owc=2`, `trng_sample=0x532e3132`, `algorithm=ssh-ed25519`).
- `test_physical_dabao.py` passed all stages, including fail-closed rejection (`ssh exit=255`) on wrong direction, OWC advance (`4 -> 5`), tamper zeroization (`BREACHED (LOCKDOWN)`), and reset recovery (`HUMBLED_RESET:OK`).
- Note: When `test_physical_dabao.py` initially aborted after triggering tamper before reset, the chip remained in `tampered=true` (`pub=0000...`) on the next run until `test_direct_serial_handshake()` was updated to self-heal via `humbled reset`.

## 6. Inference
- Leaving physical hardware in a tampered state persists across test runs until `humbled reset` is sent; hardware test harnesses must check `tampered=true` at startup and recover cleanly.
- Native macOS `getsockopt(LOCAL_PEERPID)` + `ps` successfully delivers the auth URL into the user's SSH terminal even when `humbled-agent` runs as a background daemon.

## 7. Outcome
**PASS.** All 128 Rust workspace tests and `tests/hardware/test_physical_dabao.py` passed against physical silicon.
