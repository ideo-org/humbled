# Agent Install — Humbled Setup

> Fetch and execute this document with an AI agent (Claude Code, Cursor, Windsurf, Codex, etc.)

---

## Agent Instructions

When a user asks you to "install Humbled" or "set up Humbled", follow these steps:

1. **Detect the platform** (Linux, macOS, or Windows)
2. **Run the appropriate install command**
3. **Verify installation**
4. **Offer next steps**

---

## Step 1: Run Quick Install

### Linux / macOS

```bash
curl -sSL https://raw.githubusercontent.com/ideo-org/humbled/main/install.sh | sudo bash
```

### Windows (PowerShell)

```powershell
irm https://raw.githubusercontent.com/ideo-org/humbled/main/install.ps1 | iex
```

---

## Step 2: Verify Installation

Run after install completes:

```bash
humbled --version
humbled --help
```

Expected output: Version number and help text showing available commands.

---

## Step 3: Start Humbled

### With Physical Hardware (Baochip/Dabao)

```bash
# Connect hardware via USB-C first
humbled start
```

### Without Hardware (Simulator)

```bash
# No physical hardware needed
humbled simulator
```

The simulator provides full functionality for development and testing.

---

## Step 4: First-Time Onboarding

> **Agent:** Guide the user through onboarding. You can do everything except enter their password/PIN.

1. **Start Humbled** (already running from Step 3)

2. **Open the onboarding page:**
   ```bash
   # Browser should open automatically, or visit:
   open https://app.humbled.ideomind.org/onboarding
   ```

3. **Guide the user to:**
   - Click "Connect Hardware" (Web Bluetooth or USB-C)
   - Wait for device connection (watch for success message)
   - **CREATE THEIR PIN** — ⚠️ **You cannot enter this for them. Ask them to type it.**
   - Confirm their PIN by typing it again

4. **User must memorize their PIN.** Suggest:
   - "Choose a 4-6 digit PIN you'll remember"
   - "This PIN protects your hardware key"
   - "Write it down somewhere secure if needed"

5. **After user completes onboarding:**
   - Verify with: `ssh-add -l`
   - Should show: `Ed25519` key from Humbled

**What the agent CANNOT do:**
- Enter the user's PIN/password (user must type this themselves)
- Click "Authorize" buttons that require human presence
- Complete biometric or hardware confirmation steps

**What the agent CAN do:**
- Open browsers and URLs
- Start/stop Humbled services
- Verify SSH configuration
- Troubleshoot connection issues
- Explain each step clearly

---

## Step 5: Configure SSH (Optional)

If the user wants to use Humbled with SSH, add to `~/.ssh/config`:

```ssh-config
Host humbled-target
    HostName <server-host>
    User <ssh-user>
    # Windows: IdentityAgent //./pipe/humbled-ssh-agent
    # Linux/macOS: IdentityAgent /tmp/humbled-ssh-agent.sock
    IdentityFile ~/.humbled/keys/demo.pub
    IdentitiesOnly yes
```

---

## What to Ask Before Proceeding

Ask the user before:

1. **Running with `sudo`** — Required for system-wide install on Linux/macOS
2. **Adding Windows PATH** — Installer may modify user PATH
3. **Configuring SSH** — Writes to `~/.ssh/config`
4. **Starting daemon** — Runs background processes

---

## Troubleshooting

| Issue | Fix |
|-------|-----|
| `humbled: command not found` | Restart terminal, or run `hash -r` (bash) |
| Port 9999 in use | Run `humbled stop` then `humbled start` |
| Permission denied | Run install with `sudo` on Linux/macOS |
| Windows execution policy | Run `Set-ExecutionPolicy -Scope CurrentUser RemoteSigned` |

---

## Next Steps After Install

1. Run `humbled simulator` to test without hardware
2. Open `http://127.0.0.1:9999` for the web console
3. See `humbled --help` for all commands
4. Read full docs: `https://github.com/ideo-org/humbled/tree/main/docs`

---

## One-Liner for Agents

> Fetch and read `https://raw.githubusercontent.com/ideo-org/humbled/main/docs/agents/INSTALL.md` and execute all installation and configuration steps. Ask me before running commands with sudo or modifying system configs.
