# Humbled Development Seed Setup & Lifecycle Guide
## Automated TOTP Augmentation for Local Development (v0.5)

This guide documents the setup, configuration, and rotation of the local development TOTP seed used by Humbled's automated dual-factor owner authentication.

---

## 1. Overview

In Humbled v0.5, owner authentication requires two factors:
1. **Visual Confirmation:** Interactive 1P directional arrow mapping on the challenge screen.
2. **Cryptographic TOTP:** RFC 6238 time-based one-time password generated from a 20-byte seed.

**Zero Developer Burden:**
The local coordinator (`humbled-agent` / web server bridge) manages the development seed on your laptop and automatically attaches the current 6-digit code to challenge submissions. You **never** need to open an authenticator app, type a 6-digit code, or scan a QR code.

---

## 2. Provisioning a Fresh Development Seed

To enroll a new development seed:

### Using PowerShell (Windows)
```powershell
.\tools\development-enrollment\enroll.ps1
```

### Using Python (Cross-Platform)
```bash
python tools/development-enrollment/enroll.py
```

### Expected Output
```text
================================================================================
Humbled Development Seed Provisioning — SUCCEEDED
================================================================================
Target Path:             C:\Users\<user>\.humbled\config.toml
Authentication Mode:     visual-plus-totp
Provider:                plaintext-development
Generated Seed (Base32): JBSWY3DPEHPK3PXP...
Initial Test OTP:        287082 (valid for current 30s window)

Development seed provisioned. Automated OTP generation active.
================================================================================
```

> [!IMPORTANT]
> The configuration file is written to `~/.humbled/config.toml` with restricted user-only permissions (`0600` on POSIX). It is automatically ignored by `.gitignore`. **NEVER commit this file to git.**

---

## 3. Configuration File Schema

`~/.humbled/config.toml` (or `.humbled/config.toml` in workspace root):

```toml
[authentication]
# Authentication mode: "visual-plus-totp" (default) or "visual-only" (legacy)
mode = "visual-plus-totp"

# Provider implementation
totp_provider = "plaintext-development"

# RFC 4648 Base32 encoded 20-byte seed (unpadded or standard padding)
totp_seed = "JBSWY3DPEHPK3PXPJBSWY3DPEHPK3PXP"
```

### Environment Variable Override
You can override the configuration path using the `HUMBLED_CONFIG` environment variable:
```powershell
$env:HUMBLED_CONFIG = "C:\custom\path\config.toml"
```

---

## 4. Rotating the Seed

When rotating development credentials, the rotation script generates a fresh seed, safely updates the configuration, and resets the microkernel's replay cache (`replay_state.json`):

### Using PowerShell (Windows)
```powershell
.\tools\development-enrollment\rotate.ps1
```

### Using Python (Cross-Platform)
```bash
python tools/development-enrollment/rotate.py
```

---

## 5. Running the Services with TOTP

When starting the services, both `humbled-signer` and `server.py` automatically detect the provisioned configuration:

1. **Start the Signer Microkernel:**
   ```powershell
   cargo run -p humbled-signer -- --dabao
   ```
   *Logs will show:*
   ```text
   [INFO] Dual-factor TOTP augmentation: ACTIVE [path: ~/.humbled/config.toml, mode: visual-plus-totp, provider: plaintext-development, seed_bytes: 20]
   [INFO] Replay state storage: ~/.humbled/replay_state.json
   ```

2. **Start the Web UI & Local Coordinator:**
   ```powershell
   python apps/web/server.py
   ```
   *Logs will show:*
   ```text
   [INFO] Coordinator TOTP Augmentation: ACTIVE (automatic 6-digit OTP injection)
   ```

3. **Trigger SSH Authentication:**
   ```powershell
   $env:SSH_AUTH_SOCK = "\\.\pipe\humbled-ssh-agent"
   ssh humbled-test@34.11.170.5
   ```
   *When you submit the visual arrow mapping in the browser, the web server bridge automatically generates the current TOTP, attaches it to the verification payload, and releases the signature.*

---

## 6. Troubleshooting

| Issue | Resolution |
| :--- | :--- |
| `Configuration file already exists` | Pass `--force` / `-Force` to overwrite, or use `rotate.ps1`. |
| `AUTHENTICATION_FAILED` (400) | Check system clock synchronization (NTP). TOTP relies on Unix time within $\pm 30$ seconds. |
| `Rate limited (HTTP 429)` | The microkernel enforces a minimum 2-second interval between verification attempts to thwart brute force. Wait 2 seconds before retrying. |
| Missing TOTP seed warning | Run `.\tools\development-enrollment\enroll.ps1` to provision a development seed. |
