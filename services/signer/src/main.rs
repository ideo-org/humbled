use std::env;
use std::io::{self, BufReader, BufWriter};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::thread;

use humbled_protocol::*;
use humbled_signer::SignerService;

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

fn main() -> io::Result<()> {
    print_banner();

    let args: Vec<String> = env::args().collect();
    let mut listen_addr = "127.0.0.1:44555".to_string();
    let mut comment = "humbled-hosted@xous".to_string();
    let mut auto_generate = true;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--listen" | "-l" => {
                if i + 1 < args.len() {
                    listen_addr = args[i + 1].clone();
                    i += 1;
                }
            }
            "--comment" | "-c" => {
                if i + 1 < args.len() {
                    comment = args[i + 1].clone();
                    i += 1;
                }
            }
            "--no-auto-generate" => {
                auto_generate = false;
            }
            "--help" | "-h" => {
                println!("Usage: humbled-signer [OPTIONS]");
                println!("Options:");
                println!(
                    "  --listen, -l <ADDR>      Address to listen on (default: 127.0.0.1:44555)"
                );
                println!("  --comment, -c <COMMENT>  Comment for ephemeral identity");
                println!("  --no-auto-generate       Do not generate ephemeral identity on start");
                println!("  --help, -h               Show this help message");
                return Ok(());
            }
            _ => {}
        }
        i += 1;
    }

    let signer = Arc::new(SignerService::new());

    if auto_generate {
        match signer.generate_identity(&comment) {
            Ok(pubkey) => {
                println!("[INFO] Generated ephemeral identity:");
                println!("       Fingerprint: {}", pubkey.fingerprint);
                println!(
                    "       Authorized Keys Line:\n       {}",
                    pubkey.authorized_keys_line
                );
            }
            Err(e) => {
                eprintln!("[ERROR] Failed to generate initial identity: {e}");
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
