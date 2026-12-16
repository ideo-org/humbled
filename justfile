set shell := ["sh", "-c"]
set windows-shell := ["pwsh.exe", "-NoLogo", "-Command"]
#set allow-duplicate-recipe
#set positional-arguments
set dotenv-filename := ".env"
set export

import? "local.justfile"

# Default: list all available recipes
default:
    @just --list

# Fast workspace syntax and type checking
check:
    cargo check --workspace --all-targets

# Run workspace tests (optionally pass test name/filter, e.g. `just test signing`)
test filter="":
    cargo test --workspace {{filter}}

# Format all Rust files using rustfmt
fmt:
    cargo fmt --all

# Check formatting without modifying files
fmt-check:
    cargo fmt --all -- --check

# Run clippy with warnings treated as errors
clippy:
    cargo clippy --workspace --all-targets -- -D warnings

# Alias for clippy
lint: clippy

# =========================================================================
# Hardware (Baochip) Deployment, Erase & SSH Key Management
# =========================================================================

# List all Baochip-related commands
bao:
    @just --list | grep -E "bao-|ssh-" || true

# Setup RISC-V Xous toolchains (`riscv32imac-unknown-xous-elf` + kernel) and SemVer tag (assumes `cargo` is installed)
[unix]
setup-riscv:
    cd lib/xous-core && cargo xtask install-toolkit
    git -C lib/xous-core describe --tags --match "v[0-9]*" >/dev/null 2>&1 || git -C lib/xous-core tag -a v0.10.0 -m "humbled dabao build"
    rustup target add wasm32-unknown-unknown || true

[windows]
setup-riscv:
    cd lib/xous-core; cargo xtask install-toolkit
    pwsh.exe -NoLogo -Command "git -C lib/xous-core describe --tags --match 'v[0-9]*' 2>\$null; if (\$LASTEXITCODE -ne 0) { git -C lib/xous-core tag -a v0.10.0 -m 'humbled dabao build' }"
    rustup target add wasm32-unknown-unknown

# Build custom Xous OS + standalone humbled-enclave firmware UF2 images for Baochip Dabao
bao-build:
    cd lib/xous-core && cargo xtask dabao humbled-enclave --no-timestamp --no-verify

# Boot Xous hosted-mode Dabao emulator (`dabao-emu`) with HID TCP bridge on 127.0.0.1:6197
bao-emu:
    cd lib/xous-core && cargo xtask dabao-emu --no-verify

# Flash Baochip over USB-C bootloader (preserves Slot 3 dev.key)
[unix]
bao-deploy:
    bash tools/hardware/flash_dabao.sh

[windows]
bao-deploy:
    powershell.exe -ExecutionPolicy Bypass -File .\tools\hardware\flash_dabao.ps1

# Erase Humbled enclave data on Baochip (never touches Slot 3 dev.key)
bao-erase port="" force="":
    uv run --offline --with hidapi --with pyserial python3 tools/hardware/erase_bao.py {{if port != "" { "--port " + port } else { "" }}} {{if force != "" { "--force" } else { "" }}}

# Alias for bao-erase
bao-reset port="" force="": (bao-erase port force)

# Disable bootwait for standalone power-bank boot
bao-bootwait port="":
    uv run --with pyserial python3 tools/hardware/bao_bootwait_disable.py {{if port != "" { "--port " + port } else { "" }}}

# Generate an Ed25519 Dabao signing key, save to .env, and upload to GitHub Secrets
[windows]
gen-bao-signing-key:
    pwsh -NoProfile -Command '$k = (openssl genpkey -algorithm Ed25519) -join "`n"; $k | gh secret set DABAO_SIGNING_KEY; $escaped = ($k -replace "`n", "\n"); $lines = if (Test-Path .env) { (Get-Content .env) | Where-Object { $_ -notmatch "^DABAO_SIGNING_KEY=" } } else { @() }; ($lines + "DABAO_SIGNING_KEY=`"$escaped`"") | Set-Content .env; Write-Host "[OK] Saved DABAO_SIGNING_KEY to .env and uploaded to GitHub Secrets"'

[unix]
gen-bao-signing-key:
    bash -c 'set -euo pipefail; k="$(openssl genpkey -algorithm Ed25519)"; printf "%s\n" "$k" | gh secret set DABAO_SIGNING_KEY; escaped="$(printf "%s" "$k" | awk "{printf \"%s\\\\n\", \$0}" | sed "s/\\\\n$//")"; touch .env; grep -v "^DABAO_SIGNING_KEY=" .env > .env.tmp || true; printf "DABAO_SIGNING_KEY=\"%s\"\n" "$escaped" >> .env.tmp; mv .env.tmp .env; echo "[OK] Saved DABAO_SIGNING_KEY to .env and uploaded to GitHub Secrets"'

# Add SSH public key to remote host's authorized_keys (default: humbled.pub -> point-llm)
ssh-add-key host="point-llm" user="humbled-test" pubfile="~/.ssh/humbled.pub":
    PUB_KEY="$(cat {{pubfile}})" && ssh {{host}} "sudo -u {{user}} bash -lc 'mkdir -p ~/.ssh && chmod 700 ~/.ssh && touch ~/.ssh/authorized_keys && chmod 600 ~/.ssh/authorized_keys && grep -qxF \"$PUB_KEY\" ~/.ssh/authorized_keys || printf \"%s\\n\" \"$PUB_KEY\" >> ~/.ssh/authorized_keys && echo \"[OK] Added key to ~/.ssh/authorized_keys\"'"

# Build and flash the ESP32 BLE GATT <-> Baochip UART2 bridge firmware via PlatformIO
deploy-esp32 port="":
    pio run -d firmware/esp32-ble-bridge -t upload {{if port != "" { "--upload-port " + port } else { "" }}}

# Open serial monitor for the ESP32 BLE bridge (115200 baud)
monitor-esp32 port="":
    pio device monitor -d firmware/esp32-ble-bridge -b 115200 {{if port != "" { "--port " + port } else { "" }}}

# Build & install PRODUCTION binaries (loads .env.prod -> https://app.humbled.ideomind.org) into ~/.cargo/bin
install: web-build
    bash -c 'set -a && [ -f .env.prod ] && . ./.env.prod && set +a && cargo install --offline --path apps/agent --force --locked && cargo install --offline --path services/signer --force --locked'
    @echo "[OK] Installed PRODUCTION binaries into ~/.cargo/bin (HUMBLED_APP_URL=https://app.humbled.ideomind.org): humbled, humbled-agent, humbled-signer"

# Build & install DEV binaries (loads .env -> local dev URL) into ~/.cargo/bin
install-dev: web-build
    bash -c 'set -a && [ -f .env ] && . ./.env && set +a && cargo install --offline --path apps/agent --force --locked && cargo install --offline --path services/signer --force --locked'
    @echo "[OK] Installed DEV binaries into ~/.cargo/bin (loaded from .env): humbled, humbled-agent, humbled-signer"

# Alias for install
install-ssh-agent: install

# Run the local repo `humbled` CLI directly with variadic args (builds latest debug binaries first)
humbled *args:
    cargo build --bin humbled-signer --bin humbled-agent --bin humbled
    cargo run --bin humbled -- {{args}}

# Start Baochip USB-C signer + SSH-agent (/tmp/humbled-ssh-agent.sock) + web2 UI on macOS/Linux
[unix]
stack-up:
    bash tools/hardware/stack_mac.sh up

# Stop running humbled-signer, humbled-agent, and remove SSH-agent socket
[unix]
stack-down:
    bash tools/hardware/stack_mac.sh down

# Show running signer/agent status, connected USB ports, and ssh-add -l keys
[unix]
stack-status:
    bash tools/hardware/stack_mac.sh status

# Query active running signer identity and SHA256 fingerprint via bridge CLI
info target="127.0.0.1:44555":
    cargo run -q -p humbled-xous-bridge -- --info --target {{target}}

# Sign a one-off challenge string via the bridge CLI
sign challenge="humbled-quick-test" target="127.0.0.1:44555":
    cargo run -q -p humbled-xous-bridge -- --sign "{{challenge}}" --target {{target}}

# Fast cleanup of cargo target, web2 build artifacts, and generated files
clean:
    cargo clean
    bunx rimraf apps/web2/.svelte-kit apps/web2/build apps/web2/dist apps/web2/node_modules/.vite apps/web2/src/lib/wasm/*.wasm apps/web2/src/lib/wasm/*.js

# Install or sync Lefthook git hooks
hooks:
    lefthook install

# =========================================================================
# Windows Legacy Shortcuts
# =========================================================================

# Run the 16-point environment health doctor (Windows)
doctor:
    powershell.exe -ExecutionPolicy Bypass -File .\tools\windows\doctor.ps1

# Start full Humbled stack with uncommitted primary key from .env (Windows)
start-primary:
    powershell.exe -ExecutionPolicy Bypass -File .\tools\windows\start-humbled.ps1 -Primary

# Run remote E2E authentication test against point-llm Linux VM
verify-remote:
    powershell.exe -ExecutionPolicy Bypass -File .\tools\windows\verify-remote-point-llm.ps1

# =========================================================================
# SvelteKit Web App (apps/web2) Quick Actions
# =========================================================================

# Check SvelteKit frontend diagnostics (svelte-check)
web-check:
    bun run --cwd apps/web2 check

# Build SvelteKit static client production distribution
web-build:
    bun run --cwd apps/web2 build:static

# Run SvelteKit development server (Vite dev)
web-dev:
    bun run --cwd apps/web2 dev

# Preview production build locally
web-preview:
    bun run --cwd apps/web2 preview

# Run Playwright E2E suite (apps/web2)
web-e2e:
    bun run --cwd apps/web2 test:e2e:ci

# Rebuild browser Rust WASM enclave into apps/web2/src/lib/wasm
wasm:
    wasm-pack build crates/wasm-enclave --target web --release --out-dir ../../apps/web2/src/lib/wasm
    rm -f apps/web2/src/lib/wasm/.gitignore

# Run quick local CI verification in one shot (Rust + Web)
ci: check test web-check web-build
