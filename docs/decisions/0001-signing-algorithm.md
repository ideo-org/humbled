# ADR 0001: Selection of Cryptographic Signing Algorithm

- **Status:** Accepted
- **Date:** 2026-11-20
- **Authors:** Hiro, Humbled Contributors

## Context
Humbled requires an asymmetric digital signature scheme to authenticate SSH connections. The signature scheme must satisfy the following constraints:
1. Native support in OpenSSH client (`ssh.exe`) and server without third-party plugins.
2. Constant-time execution to prevent timing and side-channel leaks.
3. Compatibility with memory-constrained microkernels (Xous) and future 32-bit RISC-V silicon targets (Baochip Dabao).
4. Deterministic signature generation (RFC 8032) to eliminate reliance on continuous runtime entropy during signing, preventing catastrophic key recovery vulnerabilities from biased RNGs.
5. Compact key and signature representations to fit within bounded microkernel IPC buffers.

## Decision
We select **`ssh-ed25519`** (Ed25519 Edwards-curve Digital Signature Algorithm, RFC 8709 / RFC 8032) as the default and primary signing algorithm for Humbled.

## Rationale
- **Pure-Rust & Constant-Time:** `ed25519-dalek` provides a pure-Rust, constant-time implementation with zero C dependencies.
- **Microkernel Alignment:** The upstream `xous-core` microkernel already includes and utilizes `curve25519-dalek` in its cryptography services, ensuring complete algorithmic compatibility and zero friction when compiling for RISC-V.
- **Deterministic Nonces:** Ed25519 derives the signing nonce $r = H(k_2 \parallel M)$ deterministically from the private seed and the message. Unlike ECDSA, where repeated or biased nonces reveal the private key, Ed25519 cannot leak keys through RNG failure during signing.
- **Compact Sizing:** The public key is 32 bytes and the signature is 64 bytes (OpenSSH wire representation is 83 bytes). This fits easily into minimal microkernel message frames and low-latency serial links.
- **Universal OpenSSH Support:** All modern OpenSSH versions (client and server) support `ssh-ed25519` out of the box with highest security preference.

## Alternatives Considered
- **RSA (ssh-rsa / rsa-sha2-512):** Rejected due to massive key sizes (2048-4096 bits), complex modular exponentiation, high memory consumption on embedded targets, and susceptibility to padding or timing attacks.
- **ECDSA (ecdsa-sha2-nistp256):** Rejected due to strict requirement for perfect per-signature entropy (bad random numbers completely leak the private key) and slower verification.
- **Post-Quantum Schemes (ML-DSA / Dilithium):** Rejected for initial PoC due to large signature sizes (several kilobytes) and incomplete standardization in base OpenSSH distributions. May be re-evaluated as an optional future extension.

## Consequences
- The signing service and protocol messages only need to handle 32-byte public keys and 64-byte raw signatures.
- IPC buffers and message envelopes remain strictly bounded (`MAX_PAYLOAD_LEN = 65536` is far larger than required).
- Security policy is simple: private keys are generated inside the signer, retained in memory, and never exported.
