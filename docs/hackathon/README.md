# Dabao Hackathon Reference

Reference links, timeline, judging criteria, and Office Hours notes for the **Dabao Hackathon** (Nov 3 – Dec 15, 2026).

---

## Primary Source

- **[Dabao Hackathon Office Hours No. 1 (PDF)](Dabao%20Hackathon%20Office%20Hours%20No.%201.pdf)** — Call #1 slides and Q&A with Mark Davis (CEO, CrossBar), Jo Sung (CTO, CrossBar), bunnie Huang (Baochip co-creator), Nicolas Bacca (ZKNOX), and Sylvain Bellemare (SureShot Labs).

---

## Official Links

### Hackathon & Community
- **Hackathon Page:** [crossbar-inc.com/pages/dabao-hackathon](https://crossbar-inc.com/pages/dabao-hackathon)
- **Submission Form:** [crossbar-inc.com/pages/dabao-submit](https://crossbar-inc.com/pages/dabao-submit)
- **CrossBar Discord (Dabao Hackathon channel):** [discord.gg/59YGJ8bkG](https://discord.gg/59YGJ8bkG)
- **Baochip Discord (CrossBar channel):** [discord.gg/rrrhQsAXFB](https://discord.gg/rrrhQsAXFB)
- **Luma Event:** [luma.com/qivci0a6](https://luma.com/qivci0a6)
- **Ostros (same die, boot & firmware as Dabao):** [crossbar-inc.com/pages/ostros](https://crossbar-inc.com/pages/ostros)

### Build & Learn
- **Baochip (RISC-V RV32):** [baochip.com](https://baochip.com) · [Interactive Pinout](https://baochip.github.io/dabao/pinout/)
- **Devcon 8 Dabao Workshop Slides:** [github.com/btchip/devcon8](https://github.com/btchip/devcon8)
- **RailBao (Example Dabao Ethereum Signer):** [ethglobal.com/showcase/railbao-1gz22](https://ethglobal.com/showcase/railbao-1gz22)
- **CrossBar GitHub (ARM M7 version, same chip):** [github.com/crossbar-inc](https://github.com/crossbar-inc)
- **CrossBar SPU Side-Channel Hooks:** [medium.com/crossbar-insights](https://medium.com/crossbar-insights)

---

## Timeline & Prizes

- **Nov 25:** Office Hours 1 of 2
- **Early Dec:** Office Hours 2 of 2
- **Dec 15, 9:00 PM ET:** Submission deadline (one link to a repo, video, or write-up)
- **Dec 15–18:** Pre-selection, followed by 5–10 live demos
- **Dec 18, 9:00 PM ET:** Winners announced
- **Prizes:** 1st: \$5K · 2nd: \$3K · 3rd: \$2K

---

## Judging Criteria

No tracks or required categories. Projects are evaluated on four criteria:
1. **Works:** A working live demo.
2. **New:** Original concept or capability.
3. **Uses the Silicon:** Exercises Baochip-1x / Dabao hardware features (BIO, MMU, crypto, IRIS, TRNG, RRAM, OWC).
4. **Open:** Source published and reproducible.

---

## Office Hours #1 Q&A Highlights

- **Scope:** Any domain works (not limited to crypto) — bare-metal, Xous, or app level, production-quality and documented so others can build on it.
- **Pins & I/O:** ~20+ usable edge pins (SPI, UART, I²C, BIO); **3.3V signalling only** (camera not fully pinned out).
- **ADC & SD Card:** 1 of 4 ADC channels is pinned out on Dabao; SD card C driver exists in CrossBar's Daric SDK.
- **FIDO2 / WebAuthn:** Runs on the DEF CON 34 badge (OpenSK-based); porting to Dabao requires a storage-layer shim (e.g. key slots).
- **Developer Mode:** Once in developer mode, anyone can load apps and read secrets — use test keys/funds only.
