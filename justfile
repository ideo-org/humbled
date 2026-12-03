# Justfile for Humbled
# Fast, one-off commands & scripting automation
# Docs: https://just.systems

set dotenv-load := true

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

# Run the 16-point environment health doctor
doctor:
    powershell.exe -ExecutionPolicy Bypass -File .\tools\windows\doctor.ps1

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

# Start full Humbled stack with uncommitted primary key from .env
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
    bun run --cwd apps/web2 build

# Run SvelteKit development server (Vite dev)
web-dev:
    bun run --cwd apps/web2 dev

# Preview production build locally
web-preview:
    bun run --cwd apps/web2 preview

# Rebuild browser Rust WASM enclave into apps/web2/src/lib/wasm
wasm:
    wasm-pack build crates/wasm-enclave --target web --release --out-dir ../../apps/web2/src/lib/wasm
    powershell -Command "Remove-Item -Force -ErrorAction SilentlyContinue apps/web2/src/lib/wasm/.gitignore"

# Run quick local CI verification in one shot (Rust + Web)
ci: fmt-check clippy test web-check web-build
