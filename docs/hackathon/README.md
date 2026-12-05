# Dabao Hackathon — Humbled

Reference materials and submission alignment for the **Dabao Hackathon** (Nov 3 – Dec 15, 2026).

---

## Reference Materials

- **[Dabao Hackathon Office Hours No. 1 (PDF)](Dabao%20Hackathon%20Office%20Hours%20No.%201.pdf)** — Call #1 slides, timeline, links, and Q&A with Mark Davis (CEO, CrossBar), Jo Sung (CTO, CrossBar), bunnie Huang (Baochip co-creator), Nicolas Bacca (ZKNOX), and Sylvain Bellemare (SureShot Labs).

### Key Dates & Links (from Office Hours No. 1)
- **Hackathon Window:** Nov 3 – Dec 15, 2026 (submission deadline: Dec 15, 9:00 PM ET)
- **Pre-selection & Live Demos:** Dec 15–18, 2026 (5–10 live demos; winners announced Dec 18, 9:00 PM ET)
- **Prizes:** 1st: \$5K · 2nd: \$3K · 3rd: \$2K
- **Official Links:**
  - Hackathon page: `crossbar-inc.com/pages/dabao-hackathon`
  - Submission form: `crossbar-inc.com/pages/dabao-submit`
  - Baochip docs & interactive pinout: `baochip.com`
  - Devcon 8 Dabao workshop slides: `github.com/btchip/devcon8`

---

## Judging Criteria Alignment

Office Hours No. 1 defines four judging pillars (**Works**, **New**, **Uses the silicon**, **Open**):

1. **Works (Live Demo):**
   - Stock OpenSSH (`ssh`, `ssh-add`, `git`) connects natively to `humbled-agent` over OS IPC and authenticates against live SSH targets after explicit `1P*` visual + TOTP authorization.
   - Interactive console at [`https://app.humbled.ideomind.org`](https://app.humbled.ideomind.org) (and local `http://127.0.0.1:9999/`) supports USB-C, Web Bluetooth (`firmware/esp32-ble-bridge`), and an in-browser Rust WASM enclave (`crates/wasm-enclave`).
   - See **[Demo & Reproduction Runbook](../humbled/demo.md)**.

2. **New:**
   - **`1P*` Multi-Hue Visual Presence Protocol:** Per-round TRNG-rotated `12`-hue / `4`-active legend (`P(12,4) = 11,880`), color-neutral `U/D/L/R/S` keypad, decoy `Skip` rounds with hardware-enforced quota, and persistent zero-time-reset brute-force escalation (`2 -> 30` rounds, exponential step-down on valid login).
   - See **[1P\* Protocol Specification](../protocols/1p-star-protocol.md)** and **[Humbled Technical Lite Paper](../humbled/humbled-litepaper.md)**.

3. **Uses the Silicon (Baochip-1x / Dabao):**
   - Hardware TRNG entropy (`DabaoTrng` with NIST SP 800-90B RCT/APT), RRAM DPA chaff/nuisance masking (`DabaoRram`), monotonic OWC anti-rollback counters (`DabaoOwc`), and active tamper zeroization (`DabaoTamper`).
   - Built for Xous OS on RISC-V (`RV32`) Dabao silicon, with `bio-sim` and `xous-core` integration.
   - See **[macOS Dabao Hardware Setup](../dabao/macos-dabao-setup.md)** and **[System Architecture](../humbled/architecture.md)**.

4. **Open (Source Published & Reproducible):**
   - Open-source repository (`GPLv3` / see `LICENSE`), reproducible cross-platform CI (`Linux`, `Windows`, `macOS`), public security audit registry (`001`–`009`), and an **[Enterprise Firmware Customization Guide](../humbled/enterprise-firmware-customization.md)**.
