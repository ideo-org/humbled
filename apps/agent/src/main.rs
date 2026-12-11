use std::env;
use std::io;
use std::net::TcpListener;
use std::sync::Arc;
use std::thread;

use humbled_agent::*;
use humbled_protocol::*;

#[cfg(windows)]
#[allow(clippy::upper_case_acronyms)]
mod win_pipe {
    use std::ffi::CString;
    use std::fs::File;
    use std::os::windows::io::FromRawHandle;
    use std::ptr;
    use std::sync::Arc;
    use std::thread;

    use crate::AgentBackend;
    use humbled_agent::handle_agent_stream;

    type HANDLE = *mut std::ffi::c_void;
    type BOOL = i32;
    type DWORD = u32;

    const INVALID_HANDLE_VALUE: HANDLE = -1isize as HANDLE;
    const PIPE_ACCESS_DUPLEX: DWORD = 0x00000003;
    const PIPE_TYPE_BYTE: DWORD = 0x00000000;
    const PIPE_READMODE_BYTE: DWORD = 0x00000000;
    const PIPE_WAIT: DWORD = 0x00000000;
    const PIPE_UNLIMITED_INSTANCES: DWORD = 255;

    extern "system" {
        fn CreateNamedPipeA(
            lpName: *const i8,
            dwOpenMode: DWORD,
            dwPipeMode: DWORD,
            nMaxInstances: DWORD,
            nOutBufferSize: DWORD,
            nInBufferSize: DWORD,
            nDefaultTimeOut: DWORD,
            lpSecurityAttributes: *mut std::ffi::c_void,
        ) -> HANDLE;

        fn ConnectNamedPipe(hNamedPipe: HANDLE, lpOverlapped: *mut std::ffi::c_void) -> BOOL;
        fn CloseHandle(hObject: HANDLE) -> BOOL;
        fn GetLastError() -> DWORD;
    }

    pub fn start_named_pipe_listener(pipe_name: String, backend: Arc<dyn AgentBackend>) {
        thread::spawn(move || {
            let c_name = CString::new(pipe_name.clone()).expect("CString conversion");
            println!("[INFO] Named pipe listener active on {}", pipe_name);

            loop {
                let handle = unsafe {
                    CreateNamedPipeA(
                        c_name.as_ptr(),
                        PIPE_ACCESS_DUPLEX,
                        PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT,
                        PIPE_UNLIMITED_INSTANCES,
                        65536,
                        65536,
                        0,
                        ptr::null_mut(),
                    )
                };

                if handle == INVALID_HANDLE_VALUE {
                    let err = unsafe { GetLastError() };
                    // ERROR_PIPE_BUSY = 231, ERROR_ACCESS_DENIED = 5
                    if err == 231 || err == 5 {
                        eprintln!(
                            "[ERROR] Named pipe '{}' is already in use by another humbled instance.",
                            pipe_name
                        );
                        eprintln!("[HINT] Run 'humbled stop' first or check if another process is using it.");
                        std::process::exit(1);
                    }
                    eprintln!("[ERROR] CreateNamedPipeA failed: error code {}", err);
                    thread::sleep(std::time::Duration::from_millis(500));
                    continue;
                }

                let connected = unsafe { ConnectNamedPipe(handle, ptr::null_mut()) };
                let err = unsafe { GetLastError() };
                // ERROR_PIPE_CONNECTED = 535
                let client_ready = connected != 0 || err == 535;

                if client_ready {
                    let backend_clone = Arc::clone(&backend);
                    let raw_handle = handle as std::os::windows::io::RawHandle;
                    let file = unsafe { File::from_raw_handle(raw_handle) };
                    thread::spawn(move || {
                        println!("[INFO] Client connected to named pipe");
                        if let Err(e) = handle_agent_stream(backend_clone.as_ref(), file) {
                            eprintln!("[INFO] Pipe client session ended: {e}");
                        }
                    });
                } else {
                    unsafe {
                        CloseHandle(handle);
                    }
                }
            }
        });
    }
}

fn print_banner(is_mock: bool, backend_target: &str) {
    println!("================================================================================");
    println!("DEVELOPMENT MODE — AUTOMATIC SIGNING — EPHEMERAL TEST IDENTITY");
    println!("================================================================================");
    println!("Humbled SSH-Agent Adapter (Phase 4 Proof of Concept)");
    if is_mock {
        println!("Mode: STANDALONE MOCK MODE (in-memory Ed25519 key)");
    } else {
        println!(
            "Mode: HOSTED MODE (connected to signer at {})",
            backend_target
        );
    }
    println!("================================================================================");
}

/// Load `KEY=VALUE` pairs from `.env` in the current working directory if not already set.
fn load_dotenv() {
    let Ok(contents) = std::fs::read_to_string(".env") else {
        return;
    };
    for raw_line in contents.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let line = line.strip_prefix("export ").map(str::trim).unwrap_or(line);
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let key = k.trim();
        if key.is_empty() || env::var_os(key).is_some() {
            continue;
        }
        let val = v.trim();
        let unquoted = if (val.starts_with('"') && val.ends_with('"') && val.len() >= 2)
            || (val.starts_with('\'') && val.ends_with('\'') && val.len() >= 2)
        {
            &val[1..val.len() - 1]
        } else {
            val
        };
        env::set_var(key, unquoted);
    }
}

fn main() -> io::Result<()> {
    load_dotenv();
    let args: Vec<String> = env::args().collect();
    let mut is_mock = false;
    let mut use_dabao = false;
    let mut use_existing = false;
    let mut custom_key_file: Option<std::path::PathBuf> = None;
    let mut signer_target = "127.0.0.1:44555".to_string();
    let mut pipe_name = r"\\.\pipe\humbled-ssh-agent".to_string();
    let mut socket_path: Option<String> = if cfg!(unix) {
        Some("/tmp/humbled-ssh-agent.sock".to_string())
    } else {
        None
    };
    let mut tcp_addr: Option<String> = None;
    let mut comment = "humbled-agent@xous".to_string();
    let mut web_ui_url = "http://127.0.0.1:9999".to_string();
    let mut http_listen: Option<String> = None;
    let mut web_dir: std::path::PathBuf = std::path::PathBuf::from("apps/web2/build");
    let mut config_path: Option<std::path::PathBuf> = None;
    let mut transport_mode = env::var("HUMBLED_TRANSPORT")
        .ok()
        .and_then(|v| humbled_agent::http_bridge::TransportMode::parse(&v))
        .unwrap_or(humbled_agent::http_bridge::TransportMode::Both);
    let mut transport_locked = false;
    let mut unprotected_bypass = false;
    let mut ble_browser_mode = env::var("HUMBLED_BLE_MODE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    let mut skip_1p_protocol = env::var("SKIP_1P_PROTOCOL")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    let mut app_origin = env::var("HUMBLED_APP_URL")
        .or_else(|_| env::var("HUMBLED_APP_ORIGIN"))
        .unwrap_or_else(|_| humbled_agent::v11_ble::DEFAULT_APP_ORIGIN.to_string());
    let mut request_timeout_secs = env::var("HUMBLED_REQUEST_TIMEOUT_SECS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(humbled_agent::v11_ble::DEFAULT_REQUEST_TIMEOUT_SECS);

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--mock" => is_mock = true,
            "--dabao" | "--static" => {
                is_mock = true;
                use_dabao = true;
            }
            "--existing" => {
                is_mock = true;
                use_existing = true;
            }
            "--key-file" | "-k" => {
                if i + 1 < args.len() {
                    is_mock = true;
                    custom_key_file = Some(std::path::PathBuf::from(&args[i + 1]));
                    i += 1;
                }
            }
            "--signer" | "-s" => {
                if i + 1 < args.len() {
                    signer_target = args[i + 1].clone();
                    i += 1;
                }
            }
            "--web-ui" | "-w" => {
                if i + 1 < args.len() {
                    web_ui_url = args[i + 1].clone();
                    i += 1;
                }
            }
            "--http-listen" | "-H" => {
                if i + 1 < args.len() {
                    http_listen = Some(args[i + 1].clone());
                    i += 1;
                }
            }
            "--web-dir" => {
                if i + 1 < args.len() {
                    web_dir = std::path::PathBuf::from(&args[i + 1]);
                    i += 1;
                }
            }
            "--config" | "-C" => {
                if i + 1 < args.len() {
                    config_path = Some(std::path::PathBuf::from(&args[i + 1]));
                    i += 1;
                }
            }
            "--transport" => {
                if i + 1 < args.len() {
                    if let Some(m) = humbled_agent::http_bridge::TransportMode::parse(&args[i + 1])
                    {
                        transport_mode = m;
                    }
                    i += 1;
                }
            }
            "--lock-transport" => {
                transport_locked = true;
            }
            "--unprotected-v01-bypass" => {
                unprotected_bypass = true;
            }
            "--ble" => {
                ble_browser_mode = true;
            }
            "--skip-1p" => {
                skip_1p_protocol = true;
            }
            "--app-origin" | "--app-url" => {
                if i + 1 < args.len() {
                    app_origin = args[i + 1].clone();
                    i += 1;
                }
            }
            "--request-timeout" => {
                if i + 1 < args.len() {
                    if let Ok(secs) = args[i + 1].parse::<u64>() {
                        request_timeout_secs = secs.max(1);
                    }
                    i += 1;
                }
            }
            "--pipe" | "-p" => {
                if i + 1 < args.len() {
                    pipe_name = args[i + 1].clone();
                    i += 1;
                }
            }
            "--socket" | "-S" => {
                if i + 1 < args.len() {
                    socket_path = Some(args[i + 1].clone());
                    i += 1;
                }
            }
            "--tcp" | "-t" => {
                if i + 1 < args.len() {
                    tcp_addr = Some(args[i + 1].clone());
                    i += 1;
                }
            }
            "--comment" | "-c" => {
                if i + 1 < args.len() {
                    comment = args[i + 1].clone();
                    i += 1;
                }
            }
            "--help" | "-h" => {
                println!("Usage: humbled-agent [OPTIONS]");
                println!("Options:");
                println!(
                    "  --mock                     Run in mock mode with internal ephemeral key"
                );
                println!(
                    "  --dabao, --static          Run in mock mode with hardcoded Dabao static test key"
                );
                println!("  --existing                 Run in mock mode with existing user key (~/.ssh/id_ed25519)");
                println!(
                    "  --key-file, -k <P>         Run in mock mode loading key from specified file"
                );
                println!(
                    "  --signer, -s <ADDR>        Address of hosted signer (default: 127.0.0.1:44555)"
                );
                println!(
                    "  --web-ui, -w <URL>         URL of visual challenge UI (default: http://127.0.0.1:9999)"
                );
                println!(
                    "  --http-listen, -H <ADDR>   Start built-in web2 REST/static coordinator bridge (e.g. 127.0.0.1:44556)"
                );
                println!(
                    "  --ble                      Enable v1.1.0 BLE browser signing flow (defaults --http-listen to 127.0.0.1:44557)"
                );
                println!(
                    "  --skip-1p                  Skip 1P* visual challenge in BLE mode (or set SKIP_1P_PROTOCOL=1)"
                );
                println!(
                    "  --app-origin, --app-url <URL> Web app origin/URL for BLE signing (or HUMBLED_APP_URL env / .env)"
                );
                println!(
                    "  --web-dir <DIR>            Static web2 directory to serve (default: apps/web2/build)"
                );
                println!(
                    "  --config, -C <PATH>        Path to ~/.humbled/config.toml for TOTP augmentation"
                );
                println!(
                    "  --transport <MODE>         Hardware channels: both (default), usb (USB direct only), esp32"
                );
                println!(
                    "  --lock-transport           Prevent UI runtime switching of hardware transport policy"
                );
                println!("  --unprotected-v01-bypass   Bypass visual challenge authorization (legacy v0.1 mode)");
                println!("  --pipe, -p <NAME>          Named pipe name (default: \\\\.\\pipe\\humbled-ssh-agent)");
                println!(
                    "  --socket, -S <PATH>        Unix domain socket path (default: /tmp/humbled-ssh-agent.sock)"
                );
                println!(
                    "  --tcp, -t <ADDR>           Also listen on TCP address (e.g. 127.0.0.1:44557)"
                );
                println!("  --comment, -c <TXT>        Identity comment for mock mode");
                println!("  --help, -h                 Show this help message");
                return Ok(());
            }
            _ => {}
        }
        i += 1;
    }

    app_origin = app_origin.trim_end_matches('/').to_string();
    if ble_browser_mode && http_listen.is_none() {
        http_listen = Some("127.0.0.1:44557".to_string());
    }

    print_banner(is_mock, &signer_target);

    let pending_registry = humbled_agent::v11_ble::PendingSignRegistry::new();

    let backend: Arc<dyn AgentBackend> = if is_mock {
        if use_dabao {
            println!("[INFO] Initializing MockBackend with hardcoded Dabao static test key...");
            let mock = Arc::new(MockBackend::dabao_static());
            if let Ok(ids) = mock.get_identities() {
                for (wire_pub, comm) in ids {
                    let fp = calculate_fingerprint(&wire_pub);
                    println!("[INFO] Dabao static identity loaded: {} ({})", fp, comm);
                }
            }
            mock
        } else if use_existing {
            let home =
                env::var("USERPROFILE").unwrap_or_else(|_| env::var("HOME").unwrap_or_default());
            let default_path = std::path::PathBuf::from(home)
                .join(".ssh")
                .join("id_ed25519");
            println!(
                "[INFO] Loading existing key from {} for MockBackend...",
                default_path.display()
            );
            match MockBackend::from_openssh_key_file(&default_path) {
                Ok(mock) => {
                    let arc_mock = Arc::new(mock);
                    if let Ok(ids) = arc_mock.get_identities() {
                        for (wire_pub, comm) in ids {
                            let fp = calculate_fingerprint(&wire_pub);
                            println!("[INFO] Existing identity loaded: {} ({})", fp, comm);
                        }
                    }
                    arc_mock
                }
                Err(e) => {
                    eprintln!(
                        "[ERROR] Could not load existing key: {e}. Falling back to ephemeral key."
                    );
                    Arc::new(MockBackend::new(&comment))
                }
            }
        } else if let Some(ref path) = custom_key_file {
            println!(
                "[INFO] Loading key from {} for MockBackend...",
                path.display()
            );
            match MockBackend::from_openssh_key_file(path) {
                Ok(mock) => {
                    let arc_mock = Arc::new(mock);
                    if let Ok(ids) = arc_mock.get_identities() {
                        for (wire_pub, comm) in ids {
                            let fp = calculate_fingerprint(&wire_pub);
                            println!("[INFO] Key file identity loaded: {} ({})", fp, comm);
                        }
                    }
                    arc_mock
                }
                Err(e) => {
                    eprintln!(
                        "[ERROR] Could not load key file: {e}. Falling back to ephemeral key."
                    );
                    Arc::new(MockBackend::new(&comment))
                }
            }
        } else {
            println!(
                "[INFO] Initializing MockBackend with comment '{}'...",
                comment
            );
            let mock = Arc::new(MockBackend::new(&comment));
            if let Ok(ids) = mock.get_identities() {
                for (wire_pub, comm) in ids {
                    let fp = calculate_fingerprint(&wire_pub);
                    println!("[INFO] Mock identity loaded: {} ({})", fp, comm);
                }
            }
            mock
        }
    } else {
        println!(
            "[INFO] Initializing HostedBackend pointing to tcp://{} (UI: {})...",
            signer_target, web_ui_url
        );
        if unprotected_bypass {
            eprintln!(
                "[WARN] Agent running with UNPROTECTED V0.1 BYPASS: Visual challenges disabled!"
            );
        }
        let extracted_port = http_listen
            .as_deref()
            .and_then(|addr| addr.rsplit(':').next())
            .and_then(|p| p.parse::<u16>().ok())
            .filter(|&p| p >= 1024)
            .unwrap_or(9999);
        Arc::new(
            HostedBackend::with_v11_options(
                &signer_target,
                &web_ui_url,
                !unprotected_bypass,
                pending_registry.clone(),
                &app_origin,
                request_timeout_secs,
                ble_browser_mode,
            )
            .with_local_http_port(extracted_port)
            .with_skip_1p_protocol(skip_1p_protocol),
        )
    };

    // Auto-export public key for setup and OpenSSH authorized_keys
    let home = env::var("USERPROFILE").unwrap_or_else(|_| env::var("HOME").unwrap_or_default());
    let ssh_dir = std::path::PathBuf::from(&home).join(".ssh");
    let _ = std::fs::create_dir_all(&ssh_dir);

    if let Ok(ids) = backend.get_identities() {
        if let Some((wire_pub, comm)) = ids.first() {
            let authorized_line = make_authorized_keys_line(wire_pub, comm);
            if comm == "dabao@humbled-chip" {
                println!(
                    "[INFO] Skipping ~/.ssh/humbled.pub export for un-onboarded dev key ({comm})"
                );
            } else {
                let target_file = ssh_dir.join("humbled.pub");
                let _ = std::fs::write(&target_file, &authorized_line);
                println!(
                    "[INFO] Exported active public key to {}",
                    target_file.display()
                );
            }
            println!("[INFO] Public key: {}", authorized_line);
        }

        #[cfg(windows)]
        {
            if let Ok(username) = env::var("USERNAME") {
                let humbled_dir = std::path::PathBuf::from(&home).join(".humbled");
                let _ = std::process::Command::new("icacls")
                    .args([
                        humbled_dir.to_string_lossy().as_ref(),
                        "/inheritance:r",
                        "/grant:r",
                        &format!("{}:(OI)(CI)F", username),
                    ])
                    .output();
            }
        }
    }

    println!("\n================================================================================");
    println!("STOCK OPENSSH CLIENT CONFIGURATION (ZERO WRAPPER)");
    println!("Add the following block to your ~/.ssh/config:");
    println!("--------------------------------------------------------------------------------");
    #[cfg(windows)]
    {
        println!("Host humbled-target");
        println!("    HostName <your-server-ip-or-host>");
        println!("    User <ssh-user>");
        println!("    IdentityAgent {}", pipe_name);
    }
    #[cfg(not(windows))]
    {
        let sock_display = socket_path
            .as_deref()
            .unwrap_or("/tmp/humbled-ssh-agent.sock");
        println!("Host humbled-target");
        println!("    HostName <your-server-ip-or-host>");
        println!("    User <ssh-user>");
        println!("    IdentityAgent {}", sock_display);
    }
    println!("--------------------------------------------------------------------------------");
    println!("Or connect directly via command line:");
    #[cfg(windows)]
    println!(
        "    ssh.exe -o \"IdentityAgent={}\" <user>@<host>",
        pipe_name
    );
    #[cfg(not(windows))]
    {
        let sock_display = socket_path
            .as_deref()
            .unwrap_or("/tmp/humbled-ssh-agent.sock");
        println!("    ssh -o IdentityAgent={} <user>@<host>", sock_display);
    }
    println!("================================================================================\n");

    let _ = (&pipe_name, &socket_path);

    if let Some(ref http_addr) = http_listen {
        let totp_cfg = DevelopmentConfig::load(config_path.as_deref()).ok();
        let endpoint_display = if cfg!(windows) {
            pipe_name.clone()
        } else {
            socket_path
                .clone()
                .unwrap_or_else(|| "/tmp/humbled-ssh-agent.sock".to_string())
        };
        let bridge_cfg = humbled_agent::http_bridge::HttpBridgeConfig {
            listen_addr: http_addr.clone(),
            signer_addr: signer_target.clone(),
            pipe_or_socket: endpoint_display,
            web_dir: web_dir.clone(),
            totp_config: totp_cfg,
            transport_mode,
            transport_locked,
            app_origin: app_origin.clone(),
            pending_registry: pending_registry.clone(),
        };
        if let Err(e) = humbled_agent::http_bridge::start_http_bridge(bridge_cfg) {
            if e.kind() == std::io::ErrorKind::AddrInUse {
                eprintln!(
                    "[ERROR] HTTP bridge port '{}' is already in use by another humbled instance.",
                    http_addr
                );
                eprintln!(
                    "[HINT] Run 'humbled stop' first or check if another process is using it."
                );
                std::process::exit(1);
            }
            eprintln!("[ERROR] Failed to start built-in web2 HTTP bridge on {http_addr}: {e}");
            std::process::exit(1);
        }
    }

    #[cfg(windows)]
    {
        win_pipe::start_named_pipe_listener(pipe_name.clone(), Arc::clone(&backend));
    }

    #[cfg(unix)]
    let mut _unix_active = false;
    #[cfg(unix)]
    if let Some(ref sock) = socket_path {
        let sock_path = if sock.starts_with("~/") {
            if let Ok(home) = std::env::var("HOME") {
                format!("{}{}", home, &sock[1..])
            } else {
                sock.clone()
            }
        } else {
            sock.clone()
        };
        let _ = std::fs::remove_file(&sock_path);
        if let Some(parent) = std::path::Path::new(&sock_path).parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let u_listener = match std::os::unix::net::UnixListener::bind(&sock_path) {
            Ok(l) => l,
            Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => {
                eprintln!(
                    "[ERROR] Unix socket '{}' is already in use by another humbled instance.",
                    sock_path
                );
                eprintln!(
                    "[HINT] Run 'humbled stop' first or check if another process is using it."
                );
                std::process::exit(1);
            }
            Err(e) => {
                eprintln!("[ERROR] Failed to bind Unix socket '{}': {}", sock_path, e);
                return Err(e);
            }
        };
        println!("[INFO] Unix domain socket listener active on {}", sock_path);
        println!("[HINT] Point OpenSSH to this agent using:");
        println!("       export SSH_AUTH_SOCK=\"{}\"", sock_path);
        println!("       ssh-add -l");
        _unix_active = true;

        let b = Arc::clone(&backend);
        thread::spawn(move || {
            for stream in u_listener.incoming() {
                match stream {
                    Ok(stream) => {
                        let peer_tty = resolve_unix_peer_tty(&stream);
                        let b_clone = Arc::clone(&b);
                        thread::spawn(move || {
                            set_current_client_tty(peer_tty);
                            let _ = handle_agent_stream(b_clone.as_ref(), stream);
                            set_current_client_tty(None);
                        });
                    }
                    Err(e) => eprintln!("[WARN] Unix socket accept error: {e}"),
                }
            }
        });
    }

    // If TCP listening is specified (or as fallback)
    if let Some(ref addr) = tcp_addr {
        let listener = TcpListener::bind(addr)?;
        println!("[INFO] Agent TCP socket active on tcp://{}", addr);

        for stream in listener.incoming() {
            match stream {
                Ok(stream) => {
                    let b = Arc::clone(&backend);
                    thread::spawn(move || {
                        println!("[INFO] Client connected to TCP agent socket");
                        if let Err(e) = handle_agent_stream(b.as_ref(), stream) {
                            eprintln!("[INFO] TCP client session ended: {e}");
                        }
                    });
                }
                Err(e) => eprintln!("[WARN] TCP accept failed: {e}"),
            }
        }
    } else {
        // Keep main thread alive for IPC listener
        println!("[INFO] Agent is running. Press Ctrl+C to terminate.");
        #[cfg(windows)]
        {
            println!("[HINT] Point OpenSSH to this agent using:");
            println!("       $env:SSH_AUTH_SOCK = \"{}\"", pipe_name);
            println!("       ssh-add.exe -l");
        }
        #[cfg(not(windows))]
        {
            let sock_display = socket_path
                .as_deref()
                .unwrap_or("/tmp/humbled-ssh-agent.sock");
            println!("[HINT] Point OpenSSH to this agent using:");
            println!("       export SSH_AUTH_SOCK=\"{}\"", sock_display);
            println!("       ssh-add -l");
        }
        println!();
        loop {
            thread::sleep(std::time::Duration::from_secs(3600));
        }
    }

    Ok(())
}
