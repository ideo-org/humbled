#!/usr/bin/env python3
"""
Humbled Development Seed Rotation Tool (PRD v0.5 Section 5 & 12)
Rotates the development TOTP seed:
1. Generates a fresh cryptographically strong 20-byte seed.
2. Updates ~/.humbled/config.toml safely.
3. Resets microkernel durable replay state (replay_state.json).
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
    parser = argparse.ArgumentParser(description="Humbled Development Seed Rotation Tool (PRD v0.5)")
    parser.add_argument("--local", "-l", action="store_true", help="Rotate .humbled/config.toml in current workspace instead of user home")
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

    raw_seed, b32_seed = generate_seed()
    test_otp = generate_test_totp(raw_seed)

    config_dir = os.path.dirname(target_path)
    os.makedirs(config_dir, exist_ok=True)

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

    # Reset durable replay state (FR-14)
    replay_path = os.path.join(config_dir, "replay_state.json")
    cleared_replay = False
    if os.path.exists(replay_path):
        try:
            os.remove(replay_path)
            cleared_replay = True
        except Exception as e:
            sys.stderr.write(f"[WARN] Could not remove old replay state at {replay_path}: {e}\n")

    print("=" * 80)
    print("Humbled Development Seed Rotation — SUCCEEDED")
    print("=" * 80)
    print(f"Target Path:             {target_path}")
    print(f"Authentication Mode:     visual-plus-totp")
    print(f"Provider:                plaintext-development")
    print(f"Rotated Seed (Base32):   {b32_seed}")
    print(f"Initial Test OTP:        {test_otp}")
    print(f"Replay State Reset:      {'YES (cleared ' + replay_path + ')' if cleared_replay else 'CLEAN (no prior state)'}")
    print()
    print("Development seed rotated successfully. Previous session state invalidated.")
    print("=" * 80)


if __name__ == "__main__":
    main()
