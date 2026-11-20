use humbled_test_support::verify_ssh_wire_signature;
use humbled_xous_bridge::HumbledClient;
use std::env;
use std::process::exit;

fn print_help() {
    println!("Humbled Xous Bridge Tool");
    println!("Usage: humbled-xous-bridge [COMMAND] [OPTIONS]");
    println!();
    println!("Commands:");
    println!("  --ping                 Send ping probe to signer and verify echo");
    println!("  --info                 Query version, capabilities, and active public key");
    println!("  --test-sign            Perform end-to-end signing and independent verification");
    println!("  --generate <COMMENT>   Request signer to generate a new ephemeral identity");
    println!();
    println!("Options:");
    println!("  --target, -t <ADDR>    Target signer address (default: 127.0.0.1:44555)");
    println!("  --help, -h             Show this help message");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut target = "127.0.0.1:44555".to_string();
    let mut command = "info".to_string();
    let mut comment_arg = "humbled-test@xous".to_string();

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--ping" => command = "ping".to_string(),
            "--info" => command = "info".to_string(),
            "--test-sign" => command = "test-sign".to_string(),
            "--generate" => {
                command = "generate".to_string();
                if i + 1 < args.len() && !args[i + 1].starts_with('-') {
                    comment_arg = args[i + 1].clone();
                    i += 1;
                }
            }
            "--target" | "-t" => {
                if i + 1 < args.len() {
                    target = args[i + 1].clone();
                    i += 1;
                }
            }
            "--help" | "-h" => {
                print_help();
                return;
            }
            _ => {}
        }
        i += 1;
    }

    println!("[INFO] Connecting to Humbled Signer at tcp://{}...", target);
    let mut client = match HumbledClient::connect(&target) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("[ERROR] Could not connect to signer at {}: {}", target, e);
            eprintln!("[HINT] Ensure 'humbled-signer' is running on {}", target);
            exit(1);
        }
    };

    match command.as_str() {
        "ping" => {
            let ping_payload = b"HUMBLED-PING-SEQUENCE-42";
            println!(
                "[TEST] Sending Ping probe: '{}'...",
                String::from_utf8_lossy(ping_payload)
            );
            match client.ping(ping_payload) {
                Ok(pong) => {
                    if pong == ping_payload {
                        println!(
                            "[PASS] Pong received with matching sequence payload: {}",
                            String::from_utf8_lossy(&pong)
                        );
                    } else {
                        eprintln!("[FAIL] Sequence payload mismatch!");
                        exit(2);
                    }
                }
                Err(e) => {
                    eprintln!("[FAIL] Ping failed: {e}");
                    exit(2);
                }
            }
        }
        "info" => {
            match client.get_version() {
                Ok(ver) => {
                    println!("[INFO] Service Name: {}", ver.name);
                    println!("[INFO] Version: {}", ver.version);
                    println!("[INFO] Tagline: {}", ver.tagline);
                    println!("[INFO] Banner: {}", ver.banner);
                }
                Err(e) => eprintln!("[WARN] Failed to get version: {e}"),
            }

            match client.get_capabilities() {
                Ok(caps) => {
                    println!("[INFO] Supported algorithms: {:?}", caps.algorithms);
                    println!("[INFO] Max payload length: {} bytes", caps.max_payload_len);
                    println!(
                        "[INFO] Hardware key protection: {}",
                        caps.hardware_key_protection
                    );
                }
                Err(e) => eprintln!("[WARN] Failed to get capabilities: {e}"),
            }

            match client.get_public_key() {
                Ok(pk) => {
                    println!("[INFO] Public Key Fingerprint: {}", pk.fingerprint);
                    println!("[INFO] Authorized Keys Line:\n{}", pk.authorized_keys_line);
                }
                Err(e) => eprintln!("[WARN] Failed to get public key: {e}"),
            }
        }
        "generate" => {
            println!(
                "[INFO] Requesting new ephemeral identity with comment '{}'...",
                comment_arg
            );
            match client.generate_identity(&comment_arg) {
                Ok(id) => {
                    println!("[PASS] Identity generated successfully!");
                    println!("       Fingerprint: {}", id.fingerprint);
                    println!(
                        "       Authorized Keys:\n       {}",
                        id.authorized_keys_line
                    );
                }
                Err(e) => {
                    eprintln!("[FAIL] Failed to generate identity: {e}");
                    exit(2);
                }
            }
        }
        "test-sign" => {
            println!("[TEST] Fetching active public key...");
            let pk = client.get_public_key().expect("Failed to get public key");

            let challenge = b"TEST-SSH-CHALLENGE-PAYLOAD-FOR-HUMBLED-SIGNER";
            println!(
                "[TEST] Requesting signature over challenge payload ({} bytes)...",
                challenge.len()
            );

            let sign_resp = client.sign(challenge).expect("Sign request failed");
            println!(
                "[INFO] Received signature: {} raw bytes, {} wire bytes (algorithm: {})",
                sign_resp.signature_raw.len(),
                sign_resp.ssh_signature_blob.len(),
                sign_resp.algorithm
            );

            println!("[TEST] Performing independent verification of SSH wire signature...");
            let valid = verify_ssh_wire_signature(
                &pk.public_key_raw,
                challenge,
                &sign_resp.ssh_signature_blob,
            );
            if valid {
                println!("[PASS] Independent signature verification SUCCEEDED!");
            } else {
                eprintln!("[FAIL] Independent signature verification FAILED!");
                exit(3);
            }
        }
        unknown => {
            eprintln!("Unknown command: {}", unknown);
            print_help();
            exit(1);
        }
    }
}
