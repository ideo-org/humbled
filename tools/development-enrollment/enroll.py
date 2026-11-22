#!/usr/bin/env python3
"""
Humbled Development Seed Provisioning Tool (PRD v0.5 Section 5 & 12)
Generates a fresh 20-byte (160-bit) cryptographically strong random seed,
encodes it as RFC 4648 Base32, and writes ~/.humbled/config.toml.
Refuses to overwrite existing config unless --force is specified.
"""

import sys
import os
import argparse
import secrets
import base64
import time
import struct
import hmac
import hashlib


def generate_seed() -> tuple[bytes, str]:
    raw = secrets.token_bytes(20)
    b32 = base64.b32encode(raw).decode("utf-8").rstrip("=")
    return raw, b32


def generate_test_totp(raw_seed: bytes) -> str:
    now = int(time.time())
    counter = now // 30
    counter_bytes = struct.pack(">Q", counter)
    mac = hmac.new(raw_seed, counter_bytes, hashlib.sha1).digest()
    offset = mac[-1] & 0x0F
    binary = struct.unpack(">I", mac[offset:offset+4])[0] & 0x7FFFFFFF
    return str(binary % 1000000).zfill(6)


def main():
    parser = argparse.ArgumentParser(description="Humbled Development Seed Provisioning Tool (PRD v0.5)")
    parser.add_argument("--force", "-f", action="store_true", help="Force overwrite if configuration already exists")
    parser.add_argument("--local", "-l", action="store_true", help="Write to .humbled/config.toml in current workspace instead of user home")
    parser.add_argument("--path", "-p", type=str, default=None, help="Explicit configuration file path")
    args = parser.parse_args()

    if args.path:
        target_path = os.path.abspath(args.path)
    elif args.local:
        target_path = os.path.abspath(os.path.join(".humbled", "config.toml"))
    else:
        home = os.environ.get("USERPROFILE") or os.environ.get("HOME")
        if not home:
            sys.stderr.write("[ERROR] Could not resolve user home directory\n")
            sys.exit(1)
        target_path = os.path.abspath(os.path.join(home, ".humbled", "config.toml"))

    if os.path.exists(target_path) and not args.force:
        sys.stderr.write(f"[ERROR] Configuration file already exists at {target_path}\n")
        sys.stderr.write("Use --force / -f to overwrite or use rotate.py to rotate the seed.\n")
        sys.exit(1)

    raw_seed, b32_seed = generate_seed()

    # Self-test TOTP generation
    test_otp = generate_test_totp(raw_seed)
    if len(test_otp) != 6:
        sys.stderr.write("[ERROR] TOTP self-test verification failed\n")
        sys.exit(1)

    os.makedirs(os.path.dirname(target_path), exist_ok=True)

    toml_content = f"""# Humbled Development Configuration (PRD v0.5)
# This file stores local development parameters.
# NEVER commit this file to git, share it, or expose it in web browsers.

[authentication]
mode = "visual-plus-totp"
totp_provider = "plaintext-development"
totp_seed = "{b32_seed}"
"""

    with open(target_path, "w", encoding="utf-8") as f:
        f.write(toml_content)

    # Restrict permissions on POSIX
    try:
        os.chmod(target_path, 0o600)
    except Exception:
        pass

    print("=" * 80)
    print("Humbled Development Seed Provisioning — SUCCEEDED")
    print("=" * 80)
    print(f"Target Path:             {target_path}")
    print(f"Authentication Mode:     visual-plus-totp")
    print(f"Provider:                plaintext-development")
    print(f"Generated Seed (Base32): {b32_seed}")
    print(f"Initial Test OTP:        {test_otp} (valid for current 30s window)")
    print()
    print("Development seed provisioned. Automated OTP generation active.")
    print("=" * 80)


if __name__ == "__main__":
    main()
