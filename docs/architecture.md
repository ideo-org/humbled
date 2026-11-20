# Humbled System Architecture

## 1. High-Level Concept

The Humbled architecture guarantees that cryptographic credentials never enter the host laptop's operating system space. The private key resides strictly within an isolated microkernel environment (hosted Xous in this PoC; physical enclave on target silicon).

```
+-------------------------------------------------------------------------+
|                              HOST SYSTEM                                |
|                                                                         |
|  +--------------------+        OpenSSH Agent Protocol                   |
|  | Windows OpenSSH    | <----------------------------------+            |
|  | (ssh.exe / ssh-add)|   (\\.\pipe\humbled-ssh-agent)      |            |
|  +--------------------+                                     |            |
|                                                             v            |
|                                                  +--------------------+  |
|                                                  |   humbled-agent    |  |
|                                                  |   (SSH Adapter)    |  |
|                                                  +--------------------+  |
|                                                             |            |
+-------------------------------------------------------------|-----------+
                                                              | Loopback TCP
                                                              | (127.0.0.1:44555)
                                                              | HMBL v1 Wire Framing
+-------------------------------------------------------------v-----------+
|                          XOUS HOSTED MICROKERNEL                        |
|                                                                         |
|  +----------------------+      Xous IPC Messages     +---------------+  |
|  | humbled-xous-bridge  | <------------------------> | humbled-signer|  |
|  | (Host Relay Client)  |                            | (Key Service) |  |
|  +----------------------+                            +---------------+  |
|                                                             |           |
|                                                    +-----------------+  |
|                                                    | Retained Key    |  |
|                                                    | (Never Exported)|  |
|                                                    +-----------------+  |
+-------------------------------------------------------------------------+
```

## 2. Humbled Wire Framing Protocol (`HMBL` v1)

All communication between host components and the Xous environment uses the strongly-typed binary wire framing protocol implemented in `crates/protocol`:

```
+-------------------+---------+--------+--------------------+--------------------+-----------------------+
| Magic (4 bytes)   | Ver (1) | Op (1) | Request ID (4 B)   | Payload Length (4) | Payload (Variable)    |
| 'H' 'M' 'B' 'L'   | 0x01    | Opcode | Big-Endian uint32  | Big-Endian uint32  | Serialized JSON/Bytes |
+-------------------+---------+--------+--------------------+--------------------+-----------------------+
```

### Opcodes
- `0x00` (`Opcode::Ping`): Loopback sequence verification (returns matching sequence bytes).
- `0x01` (`Opcode::GetVersion`): Returns service name, version, tagline, and development banner.
- `0x02` (`Opcode::GetCapabilities`): Returns supported algorithms (`ssh-ed25519`) and security policies.
- `0x03` (`Opcode::GenerateEphemeralIdentity`): Requests generation of fresh in-memory Ed25519 keypair.
- `0x04` (`Opcode::GetPublicKey`): Returns raw public key, OpenSSH wire blob, authorized_keys line, and SHA256 fingerprint.
- `0x05` (`Opcode::Sign`): Takes challenge data payload and returns raw signature (64 bytes) and OpenSSH signature blob.

## 3. Security Boundary & Negative Guarantees
- **No Export:** There is no opcode or API endpoint for private key export. Calling `export_private_key()` in Rust returns `Err(SignerError::NotPermitted)`.
- **Constant-Time Cryptography:** Key operations use pure-Rust `ed25519-dalek` with constant-time scalar arithmetic.
- **Development Banner:** All binaries clearly announce:
  `DEVELOPMENT MODE — AUTOMATIC SIGNING — EPHEMERAL TEST IDENTITY`
