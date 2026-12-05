# Humbled Environment Discovery Report (Phase 0)

## 1. Host Operating System
- **Operating System:** Microsoft Windows Server 2022 Datacenter
- **OS Version:** 10.0.20348 (Build 20348)
- **Architecture:** 64-bit (`x86_64`)
- **Execution Context:** Virtual Machine (Non-Administrator user session)

## 2. Toolchains & Compilers
- **Rust Compiler:** `rustc 1.98.1 (48a229cea 2026-09-01)`
- **Cargo:** `cargo 1.98.1 (797e8a9bc 2026-08-05)`
- **Default Rust Target:** `stable-x86_64-pc-windows-gnu`
- **MinGW GCC:** `gcc.exe (x86_64-posix-seh-rev1, Built by MinGW-Builds project) 16.2.0` at `N:\Apps\scoop\apps\mingw\current\bin\gcc.exe`
- **Git:** `git version 2.55.0.windows.5` at `N:\Apps\scoop\apps\git\current\cmd\git.exe`
- **Python:** `Python 3.14.7` at `N:\Apps\scoop\shims\python.exe`
- **uv:** `uv 0.12.10 (3c979abda 2026-09-04 x86_64-pc-windows-msvc)` at `N:\Apps\scoop\shims\uv.exe`

## 3. Windows OpenSSH Capabilities
- **Location:** `C:\Windows\System32\OpenSSH\`
- **Client (`ssh.exe`):** `OpenSSH_for_Windows_9.5p2, LibreSSL 3.8.2`
- **Agent Client (`ssh-add.exe`):** `OpenSSH_for_Windows_9.5p2`
- **IPC Support:** Windows Named Pipes (`\\.\pipe\...`) via `SSH_AUTH_SOCK` environment variable and `IdentityAgent` directive.

## 4. Container & Docker Environment
- **Docker Client:** `29.1.5`
- **Docker Daemon:** Remote daemon (`Server: 29.7.2`, Ubuntu 22.04 LTS kernel 6.8.0-1017-gcp) accessed via SSH tunnel (`DOCKER_HOST="ssh://point-llm"`).
- **Filesystem Boundary:** Because the Docker daemon executes on a remote host, local Windows drives (`N:\...`) cannot be directly volume-mounted via `-v`. File transfer into and out of containers is performed reliably using `docker create`, `docker cp`, and standard input piping (`/dev/stdin`).

## 5. Pinned Upstream Repositories
- **Baochip BIO Simulator:** `https://github.com/baochip/bio-sim.git` pinned at commit `7e9c9615e1c900c7ddae1c4645a87078b217abc3`.
- **Xous Microkernel Core:** `https://github.com/betrusted-io/xous-core.git` pinned at commit `31fbe2306db5bc2df737b12369e350f1a1eec58b`.
- **Lockfile Reference:** Documented in [tools/upstreams.lock](file:///N:/hack/humbled/tools/upstreams.lock).
