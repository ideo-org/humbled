#!/usr/bin/env python3
"""
Test SSH Server for Humbled Phase 5 End-to-End Authentication.
Provides a strict, non-privileged OpenSSH-compatible server using asyncssh.
Enforces:
- Public-key authentication ONLY (no password fallback)
- Ed25519 host key
- Reads authorized keys from specified path via `authorized_client_keys`
"""

import argparse
import asyncio
import os
import sys
import asyncssh

class HumbledSSHServer(asyncssh.SSHServer):
    def connection_made(self, conn):
        print(f"[SSHD] Connection received from {conn.get_extra_info('peername')[0]}")

    def begin_auth(self, username):
        print(f"[SSHD] Authentication started for user '{username}'")
        return True

    def public_key_auth_supported(self):
        return True

    def password_auth_supported(self):
        return False

async def handle_client(process):
    process.stdout.write("HUMBLED_SSH_AUTH_SUCCESS: Authenticated via hosted Xous signer!\n")
    process.exit(0)

async def main():
    parser = argparse.ArgumentParser(description="Humbled Test SSH Server")
    parser.add_argument("--port", "-p", type=int, default=22222, help="Port to listen on")
    parser.add_argument("--authorized-keys", "-a", required=True, help="Path to authorized_keys file")
    parser.add_argument("--host-key", "-k", default=None, help="Path to host private key")
    args = parser.parse_args()

    # Load host key or generate ephemeral host key
    if args.host_key and os.path.exists(args.host_key):
        host_key = asyncssh.read_private_key(args.host_key)
    else:
        print("[SSHD] Generating ephemeral Ed25519 host key...")
        host_key = asyncssh.generate_private_key("ssh-ed25519")

    print(f"[SSHD] Starting SSH test server on 127.0.0.1:{args.port}...")
    print(f"[SSHD] Loading authorized keys from {args.authorized_keys}...")
    print("[SSHD] Authentication policy: Publickey ONLY (Password fallback DISABLED)")

    server = await asyncssh.create_server(
        HumbledSSHServer,
        "127.0.0.1",
        args.port,
        server_host_keys=[host_key],
        authorized_client_keys=args.authorized_keys,
        process_factory=handle_client,
    )

    print(f"[SSHD] Server is ready and listening on port {args.port}!")
    sys.stdout.flush()

    try:
        await server.wait_closed()
    except (asyncio.CancelledError, KeyboardInterrupt):
        print("[SSHD] Shutting down...")

if __name__ == "__main__":
    asyncio.run(main())
