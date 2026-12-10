use std::env;
use std::io::{self, BufReader, BufWriter};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::Arc;
use std::thread;

use humbled_protocol::*;
use humbled_signer::{DabaoHidHardware, DabaoSerialHardware, SignerService};

fn handle_client(stream: TcpStream, signer: Arc<SignerService>) -> io::Result<()> {
    let peer = stream
        .peer_addr()
        .map(|a| a.to_string())
        .unwrap_or_else(|_| "unknown".to_string());
    println!("[INFO] Client connected from {}", peer);

    let mut reader = BufReader::new(stream.try_clone()?);
    let mut writer = BufWriter::new(stream);

    loop {
        match Request::read_from(&mut reader) {
            Ok(req) => {
                let op = req.op;
                let id = req.req_id;
                let resp = signer.dispatch(&req);
                let st = resp.status;

                println!(
                    "[INFO] [req:{id}] Opcode: {:?} -> Status: {:?} (payload {} bytes)",
                    op,
                    st,
                    resp.payload.len()
                );

                if let Err(e) = resp.write_to(&mut writer) {
                    eprintln!("[ERROR] Failed to send response: {e}");
                    break;
                }
            }
            Err(ProtocolError::Io(ref e))
                if e.contains("UnexpectedEof")
                    || e.contains("An existing connection was forcibly closed")
                    || e.contains("connection reset") =>
            {
                println!("[INFO] Client {} disconnected gracefully", peer);
                break;
            }
            Err(e) => {
                eprintln!("[WARN] Protocol error from client {}: {}", peer, e);
                break;
            }
        }
    }

    Ok(())
}

fn print_banner() {
    println!("================================================================================");
    println!("{}", DEV_MODE_BANNER);
    println!("================================================================================");
    println!("Humbled Hosted Signer Service (Phase 2 & Phase 3 Proof of Concept)");
    println!("Hardware private key export: DISABLED PERMANENTLY");
    println!("Host execution context: Software simulation / Hosted Xous environment");
    println!("Tagline: {}", PRODUCT_TAGLINE);
    println!("================================================================================");
}

enum KeyMode {
    Ephemeral,
    Primary,
    DabaoStatic,
    ExistingKey,
    KeyFile(PathBuf),
    PubKeyFile(PathBuf),
    None,
}

fn main() -> io::Result<()> {
    print_banner();

    let args: Vec<String> = env::args().collect();
    let mut listen_addr = "127.0.0.1:44555".to_string();
    let mut comment = "humbled-hosted@xous".to_string();
    let mut key_mode = KeyMode::Ephemeral;
    let mut bypass_auth = false;
    let mut secret_char = DEFAULT_SECRET_CHAR;
    let mut password: Option<String> = None;
    let mut rounds: Option<u32> = None;
    let mut config_path_override: Option<PathBuf> = None;
    let mut direct_totp_seed: Option<String> = None;
    let mut replay_state_path_override: Option<PathBuf> = None;
    let mut disable_totp = false;
    let mut serial_port: Option<String> = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--listen" | "-l" => {
                if i + 1 < args.len() {
                    listen_addr = args[i + 1].clone();
                    i += 1;
                }
            }
            "--config" | "-C" => {
                if i + 1 < args.len() {
                    config_path_override = Some(PathBuf::from(&args[i + 1]));
                    i += 1;
                }
            }
            "--totp-seed" => {
                if i + 1 < args.len() {
                    direct_totp_seed = Some(args[i + 1].clone());
                    i += 1;
                }
            }
            "--replay-state" => {
                if i + 1 < args.len() {
                    replay_state_path_override = Some(PathBuf::from(&args[i + 1]));
                    i += 1;
                }
            }
            "--no-totp" => {
                disable_totp = true;
            }
            "--comment" | "-c" => {
                if i + 1 < args.len() {
                    comment = args[i + 1].clone();
                    i += 1;
                }
            }
            "--primary" | "--env-key" => {
                key_mode = KeyMode::Primary;
            }
            "--dabao" | "--static" => {
                key_mode = KeyMode::DabaoStatic;
            }
            "--existing" => {
                key_mode = KeyMode::ExistingKey;
            }
            "--key-file" | "-k" => {
                if i + 1 < args.len() {
                    key_mode = KeyMode::KeyFile(PathBuf::from(&args[i + 1]));
                    i += 1;
                }
            }
            "--pubkey" => {
                if i + 1 < args.len() {
                    key_mode = KeyMode::PubKeyFile(PathBuf::from(&args[i + 1]));
                    i += 1;
                }
            }
            "--secret-char" => {
                if i + 1 < args.len() {
                    if let Some(c) = args[i + 1].chars().next() {
                        secret_char = if c.is_ascii_alphabetic() {
                            c.to_ascii_uppercase()
                        } else {
                            c
                        };
                    }
                    i += 1;
                }
            }
            "--password" | "-p" => {
                if i + 1 < args.len() {
                    password = Some(args[i + 1].clone());
                    i += 1;
                }
            }
            "--rounds" | "-r" => {
                if i + 1 < args.len() {
                    if let Ok(r) = args[i + 1].parse::<u32>() {
                        rounds = Some(r.clamp(1, 15));
                    }
                    i += 1;
                }
            }
            "--unprotected-v01-bypass" => {
                bypass_auth = true;
            }
            "--no-auto-generate" => {
                key_mode = KeyMode::None;
            }
            "--serial" => {
                if i + 1 < args.len() {
                    serial_port = Some(args[i + 1].clone());
                    i += 1;
                }
            }
            "--hardware" => {
                serial_port = Some("auto".to_string());
            }
            "--help" | "-h" => {
                println!("Usage: humbled-signer [OPTIONS]");
                println!("Options:");
                println!(
                    "  --listen, -l <ADDR>      Address to listen on (default: 127.0.0.1:44555)"
                );
                println!("  --config, -C <PATH>      Path to ~/.humbled/config.toml (development configuration)");
                println!(
                    "  --totp-seed <BASE32>     Direct TOTP Base32 secret seed (v0.5 dual-factor)"
                );
                println!("  --replay-state <PATH>    Path to replay state file (default: ~/.humbled/replay_state.json)");
                println!(
                    "  --no-totp                Disable TOTP validation (visual challenge only)"
                );
                println!("  --primary, --env-key     Use primary microkernel identity (from .env / environment)");
                println!("  --dabao, --static        Use hardcoded Dabao static key (deterministic for testing)");
                println!("  --existing               Use existing user key (~/.ssh/id_ed25519)");
                println!(
                    "  --key-file, -k <PATH>    Load private key from specified OpenSSH key file"
                );
                println!(
                    "  --pubkey <PATH>          Load OpenSSH .pub file only (no private key, for BLE-only signing)"
                );
                println!("  --secret-char <CHAR>     Set secret visual challenge character (default: 'K')");
                println!("  --password, -p <PASS>    Set multi-character password (e.g., 'K9', 'SECRET')");
                println!("  --rounds, -r <ROUNDS>    Set number of challenge rounds (default: 1 or 2 with password)");
                println!("  --unprotected-v01-bypass Legacy bypass mode: sign automatically without visual challenge");
                println!("  --comment, -c <COMMENT>  Comment for ephemeral identity");
                println!(
                    "  --serial <PORT>          Connect to physical Baochip Dabao USB serial port"
                );
                println!(
                    "  --hardware               Auto-detect physical Baochip Dabao USB serial port"
                );
                println!("  --no-auto-generate       Do not load or generate identity on start");
                println!("  --help, -h               Show this help message");
                return Ok(());
            }
            _ => {}
        }
        i += 1;
    }

    let signer = match key_mode {
        KeyMode::Primary => Arc::new(SignerService::primary()),
        KeyMode::None => Arc::new(SignerService::empty()),
        _ => Arc::new(SignerService::new()),
    };
    if bypass_auth {
        eprintln!("[WARN] UNPROTECTED V0.1 BYPASS MODE ACTIVATED!");
        eprintln!("[WARN] Visual challenge authorization is DISABLED.");
        signer.set_require_authorization(false);
    } else {
        println!(
            "[INFO] 1P* Challenge-gated signing authorization ACTIVE (per-round legend rotation)."
        );
        if let Some(pass) = password {
            let char_count = pass.chars().count();
            signer.set_1p_star_credentials(&pass, rounds, None, true);
            let policy = signer.get_auth_policy();
            println!(
                "[INFO] 1P* Password: (length: {} UTF-8 characters)",
                char_count
            );
            println!(
                "[INFO] 1P* Rounds: SSH={} | Admin={} (cyclic indexing + decoy Skip rounds)",
                policy.ssh_effective_rounds, policy.admin_effective_rounds
            );
        } else {
            let single = secret_char.to_string();
            signer.set_1p_star_credentials(&single, rounds, None, true);
            let policy = signer.get_auth_policy();
            println!(
                "[INFO] 1P* Policy: SSH={} rounds, Admin={} rounds (secret redacted)",
                policy.ssh_effective_rounds, policy.admin_effective_rounds
            );
        }
    }

    // Configure TOTP dual-factor owner authentication (v0.5)
    if !disable_totp && !bypass_auth {
        if let Some(seed_b32) = direct_totp_seed {
            match humbled_protocol::totp::decode_base32_seed(&seed_b32) {
                Ok(raw) => {
                    println!("[INFO] Dual-factor TOTP augmentation: CONFIGURED (CLI argument)");
                    signer.set_totp_seed(Some(raw));
                }
                Err(e) => eprintln!("[ERROR] Invalid CLI TOTP seed base32: {e}"),
            }
        } else {
            // Attempt to load from configuration file
            match DevelopmentConfig::load(config_path_override.as_deref()) {
                Ok(config) => {
                    println!(
                        "[INFO] Dual-factor TOTP augmentation: ACTIVE [{}]",
                        config.redacted_summary()
                    );
                    signer.set_totp_seed(Some(config.totp_seed_raw));

                    // Default replay state location in same directory as config
                    if replay_state_path_override.is_none() {
                        if let Some(parent) = config.path.parent() {
                            let default_replay = parent.join("replay_state.json");
                            signer.set_replay_state_path(&default_replay);
                            println!("[INFO] Replay state storage: {}", default_replay.display());
                        }
                    }
                }
                Err(ConfigError::NotFound(_)) => {
                    println!("[INFO] No TOTP config found. Operating in visual-only mode.");
                }
                Err(e) => {
                    eprintln!("[WARN] Error loading development config: {e}. Falling back to visual-only.");
                }
            }
        }

        if let Some(replay_path) = replay_state_path_override {
            signer.set_replay_state_path(&replay_path);
            println!(
                "[INFO] Replay state storage override: {}",
                replay_path.display()
            );
        }
    }

    match key_mode {
        KeyMode::Primary => {
            if let Ok(keys) = signer.list_keys() {
                if let Some(pubkey) = keys.keys.first() {
                    println!(
                        "[INFO] Loaded primary microkernel identity (from .env / environment):"
                    );
                    println!("       Fingerprint: {}", pubkey.fingerprint);
                    println!(
                        "       Authorized Keys Line:\n       {}",
                        pubkey.authorized_keys_line
                    );
                }
            }
        }
        KeyMode::DabaoStatic => {
            if let Ok(keys) = signer.list_keys() {
                if let Some(pubkey) = keys.keys.first() {
                    println!("[INFO] Loaded hardcoded Dabao static test identity:");
                    println!("       Fingerprint: {}", pubkey.fingerprint);
                    println!(
                        "       Authorized Keys Line:\n       {}",
                        pubkey.authorized_keys_line
                    );
                }
            }
        }
        KeyMode::ExistingKey => {
            let home =
                env::var("USERPROFILE").unwrap_or_else(|_| env::var("HOME").unwrap_or_default());
            let default_path = PathBuf::from(home).join(".ssh").join("id_ed25519");
            println!(
                "[INFO] Loading existing OpenSSH key from {}...",
                default_path.display()
            );
            match std::fs::read_to_string(&default_path) {
                Ok(content) => match parse_openssh_ed25519_private_key(&content) {
                    Ok((seed, comment)) => match signer.load_from_seed(seed, &comment) {
                        Ok(pubkey) => {
                            println!("[INFO] Successfully loaded existing identity:");
                            println!("       Fingerprint: {}", pubkey.fingerprint);
                            println!(
                                "       Authorized Keys Line:\n       {}",
                                pubkey.authorized_keys_line
                            );
                        }
                        Err(e) => eprintln!("[ERROR] Failed to load existing key into signer: {e}"),
                    },
                    Err(e) => eprintln!("[ERROR] Failed to parse existing OpenSSH key: {e}"),
                },
                Err(e) => eprintln!(
                    "[ERROR] Failed to read key file {}: {e}",
                    default_path.display()
                ),
            }
        }
        KeyMode::KeyFile(ref path) => {
            println!("[INFO] Loading OpenSSH key from {}...", path.display());
            match std::fs::read_to_string(path) {
                Ok(content) => match parse_openssh_ed25519_private_key(&content) {
                    Ok((seed, comment)) => match signer.load_from_seed(seed, &comment) {
                        Ok(pubkey) => {
                            println!("[INFO] Successfully loaded key from file:");
                            println!("       Fingerprint: {}", pubkey.fingerprint);
                            println!(
                                "       Authorized Keys Line:\n       {}",
                                pubkey.authorized_keys_line
                            );
                        }
                        Err(e) => eprintln!("[ERROR] Failed to load key into signer: {e}"),
                    },
                    Err(e) => eprintln!("[ERROR] Failed to parse key file: {e}"),
                },
                Err(e) => eprintln!("[ERROR] Failed to read key file {}: {e}", path.display()),
            }
        }
        KeyMode::PubKeyFile(ref path) => {
            println!(
                "[INFO] Loading public-key-only hardware identity from {}...",
                path.display()
            );
            match std::fs::read_to_string(path) {
                Ok(content) => match signer.load_public_key_only(&content) {
                    Ok(pubkey) => {
                        println!("[INFO] Loaded public-key-only identity (no private key, BLE/external signing only):");
                        println!("       Fingerprint: {}", pubkey.fingerprint);
                        println!(
                            "       Authorized Keys Line:\n       {}",
                            pubkey.authorized_keys_line
                        );
                    }
                    Err(e) => eprintln!("[ERROR] Failed to parse public key file: {e}"),
                },
                Err(e) => eprintln!(
                    "[ERROR] Failed to read public key file {}: {e}",
                    path.display()
                ),
            }
        }
        KeyMode::Ephemeral => match signer.generate_identity(&comment) {
            Ok(pubkey) => {
                println!("[INFO] Generated ephemeral identity:");
                println!("       Fingerprint: {}", pubkey.fingerprint);
                println!(
                    "       Authorized Keys Line:\n       {}",
                    pubkey.authorized_keys_line
                );
            }
            Err(e) => eprintln!("[ERROR] Failed to generate initial identity: {e}"),
        },
        KeyMode::None => {
            println!("[INFO] Running without initial identity. Waiting for GenerateEphemeralIdentity request.");
        }
    }

    if let Some(ref port_spec) = serial_port {
        let mut hid_attached = false;
        if port_spec == "auto" || port_spec == "hid" {
            match DabaoHidHardware::connect_auto() {
                Ok((hid_hw, info)) => match signer.attach_hardware_hid(hid_hw, &info) {
                    Ok(pubkey) => {
                        hid_attached = true;
                        println!(
                            "[REAL HARDWARE SILICON] Physical Baochip Dabao attached over USB HID ({}, {})!",
                            info.chip, info.os
                        );
                        println!(
                            "       OWC Counter: {} | TRNG Sample: 0x{}",
                            info.owc, info.trng_hex
                        );
                        println!("       Fingerprint: {}", pubkey.fingerprint);
                        println!(
                            "       Authorized Keys Line:\n       {}",
                            pubkey.authorized_keys_line
                        );
                    }
                    Err(e) => {
                        eprintln!("[ERROR] Failed to attach Dabao HID identity: {e}");
                        std::process::exit(1);
                    }
                },
                Err(e) => {
                    eprintln!("[WARN] USB HID probe failed: {e}");
                    if port_spec == "hid" {
                        std::process::exit(1);
                    }
                }
            }
        }
        if !hid_attached && port_spec != "hid" {
            let resolved_port = if port_spec == "auto" {
                DabaoSerialHardware::autodetect_port().ok_or_else(|| {
                    io::Error::new(
                        io::ErrorKind::NotFound,
                        "No physical Baochip Dabao USB HID or serial device found",
                    )
                })?
            } else {
                port_spec.clone()
            };

            println!(
                "[INFO] Connecting to physical Baochip Dabao silicon on {}...",
                resolved_port
            );
            match DabaoSerialHardware::connect(&resolved_port) {
                Ok((hw, info)) => match signer.attach_hardware_serial(hw, &info) {
                    Ok(pubkey) => {
                        println!(
                            "[REAL HARDWARE SILICON] Physical Baochip Dabao attached ({}, {})!",
                            info.chip, info.os
                        );
                        println!(
                            "       OWC Counter: {} | TRNG Sample: 0x{}",
                            info.owc, info.trng_hex
                        );
                        println!("       Fingerprint: {}", pubkey.fingerprint);
                        println!(
                            "       Authorized Keys Line:\n       {}",
                            pubkey.authorized_keys_line
                        );
                    }
                    Err(e) => {
                        eprintln!("[ERROR] Failed to attach Dabao hardware identity: {e}");
                        std::process::exit(1);
                    }
                },
                Err(e) => {
                    eprintln!("[ERROR] Failed to connect to physical Dabao hardware: {e}");
                    std::process::exit(1);
                }
            }
        }
    }

    let listener = TcpListener::bind(&listen_addr)?;
    println!("[INFO] Signer service listening on tcp://{}", listen_addr);

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let signer_clone = Arc::clone(&signer);
                thread::spawn(move || {
                    if let Err(e) = handle_client(stream, signer_clone) {
                        eprintln!("[ERROR] Client error: {e}");
                    }
                });
            }
            Err(e) => {
                eprintln!("[WARN] Accept failed: {e}");
            }
        }
    }

    Ok(())
}
