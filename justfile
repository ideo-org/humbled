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
# Hardware Deployment, Erase & CLI / SSH-Agent Installation
# =========================================================================

# Build custom Xous OS + dabao-console firmware UF2 images for Baochip Dabao
build-bao:
    cd .ai/references/xous-core && cargo xtask dabao dabao-console --no-timestamp --kernel-feature debug-proc

# Flash Baochip Dabao UF2 images over USB-C bootloader (preserves Slot 3 dev.key)
[unix]
deploy-bao:
    bash tools/hardware/flash_dabao.sh

[windows]
deploy-bao:
    powershell.exe -ExecutionPolicy Bypass -File .\tools\hardware\flash_dabao.ps1

# Safely erase/reset Humbled enclave data on Baochip Dabao + host scratch files (never touches Slot 3 dev.key)
erase-bao port="" force="":
    uv run --with pyserial python3 tools/hardware/erase_bao.py {{if port != "" { "--port " + port } else { "" }}} {{if force != "" { "--force" } else { "" }}}

# Alias for erase-bao
reset-bao port="" force="": (erase-bao port force)

# Disable bootwait in Baochip boot1 REPL and boot Xous (enables standalone power-bank boot)
bao-bootwait-disable port="":
    uv run --with pyserial python3 tools/hardware/bao_bootwait_disable.py {{if port != "" { "--port " + port } else { "" }}}

# Authorize the currently sealed Baochip hardware public key on point-llm (humbled-test)
authorize-point-llm host="point-llm" remote_user="humbled-test":
    bash tools/hardware/authorize_point_llm.sh "{{host}}" "{{remote_user}}"

# Build and flash the ESP32 BLE GATT <-> Baochip UART2 bridge firmware via PlatformIO
deploy-esp32 port="":
    pio run -d firmware/esp32-ble-bridge -t upload {{if port != "" { "--upload-port " + port } else { "" }}}

# Open serial monitor for the ESP32 BLE bridge (115200 baud)
monitor-esp32 port="":
    pio device monitor -d firmware/esp32-ble-bridge -b 115200 {{if port != "" { "--port " + port } else { "" }}}

# Build & install PRODUCTION binaries (loads .env.prod -> https://app.humbled.ideomind.org) into ~/.cargo/bin
install:
    bash -c 'set -a && [ -f .env.prod ] && . ./.env.prod && set +a && cargo install --offline --path apps/agent --force --locked && cargo install --offline --path services/signer --force --locked'
    @echo "[OK] Installed PRODUCTION binaries into ~/.cargo/bin (HUMBLED_APP_URL=https://app.humbled.ideomind.org): humbled, humbled-agent, humbled-signer"

# Build & install DEV binaries (loads .env -> local dev URL) into ~/.cargo/bin
install-dev:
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

# Fast cleanup of cargo target build artifacts
clean:
    cargo clean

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
