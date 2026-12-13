//! Humbled Terminal Plugin & SSH Helper (`humbled`)
//!
//! Displays the single-use 6-digit device authorization code and `/oauth/device`
//! instructions directly inside the user's `ssh` terminal session, and acts as
//! an `SSH_ASKPASS` / status helper when configured with stock OpenSSH.

use std::env;
use std::net::{SocketAddr, TcpStream};
#[cfg(unix)]
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::Deserialize;

/// Git-describe version (e.g., "v1.4.0-9-g4f083b3") embedded at compile time.
const VERSION: &str = git_version::git_version!(
    args = ["--tags", "--always", "--dirty"],
    fallback = "unknown"
);

#[derive(Deserialize, Debug, Clone)]
struct ActiveSessionFile {
    #[serde(default)]
    session_id: String,
    #[serde(default)]
    device_code: String,
    #[serde(default)]
    formatted_code: String,
    #[serde(default)]
    device_url: String,
    #[serde(default)]
    auth_url: String,
    #[serde(default)]
    key_fingerprint: String,
    #[serde(default)]
    timeout_secs: u64,
    #[serde(default)]
    status: String,
    #[serde(default)]
    timestamp: u64,
}

fn candidate_session_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Ok(home) = env::var("USERPROFILE").or_else(|_| env::var("HOME")) {
        paths.push(
            PathBuf::from(home)
                .join(".humbled")
                .join("active_session.json"),
        );
    }
    paths.push(PathBuf::from(".ai").join("humbled_active_session.json"));
    paths
}

fn read_latest_session() -> Option<ActiveSessionFile> {
    for path in candidate_session_paths() {
        if let Ok(raw) = std::fs::read_to_string(&path) {
            if let Ok(parsed) = serde_json::from_str::<ActiveSessionFile>(&raw) {
                return Some(parsed);
            }
        }
    }
    None
}

fn default_auth_sock() -> String {
    if let Ok(existing) = env::var("HUMBLED_AUTH_SOCK") {
        if !existing.trim().is_empty() {
            return existing;
        }
    }
    if cfg!(windows) {
        r"\\.\pipe\humbled-ssh-agent".to_string()
    } else {
        "/tmp/humbled-ssh-agent.sock".to_string()
    }
}

fn print_device_instructions(session: &ActiveSessionFile) {
    let code = if !session.formatted_code.is_empty() {
        session.formatted_code.clone()
    } else if session.device_code.len() == 6 {
        format!(
            "{}-{}",
            &session.device_code[..3],
            &session.device_code[3..]
        )
    } else {
        session.device_code.clone()
    };
    let device_url = if session.device_url.is_empty() {
        "http://127.0.0.1:9999/oauth/device"
    } else {
        session.device_url.as_str()
    };
    let timeout = if session.timeout_secs == 0 {
        60
    } else {
        session.timeout_secs
    };

    eprintln!();
    eprintln!("================================================================================");
    eprintln!("  HUMBLED HARDWARE AUTHORIZATION REQUIRED");
    eprintln!("--------------------------------------------------------------------------------");
    eprintln!("  1. Open in your browser:  {device_url}");
    if !session.auth_url.is_empty() {
        eprintln!("     Direct one-time URL:   {}", session.auth_url);
    }
    if !code.is_empty() {
        eprintln!("  2. Enter one-time code:   {code}  (single-use, expires in {timeout}s)");
    }
    if !session.key_fingerprint.is_empty() {
        eprintln!("     Signing identity:      {}", session.key_fingerprint);
    }
    eprintln!("================================================================================");
    eprintln!();
}

struct OnDemandAgentGuard {
    agent: Option<Child>,
    signer: Option<Child>,
}

impl Drop for OnDemandAgentGuard {
    fn drop(&mut self) {
        if let Some(mut child) = self.agent.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        if let Some(mut child) = self.signer.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn is_tcp_open(addr: &str) -> bool {
    addr.parse::<SocketAddr>()
        .ok()
        .map(|sa| TcpStream::connect_timeout(&sa, Duration::from_millis(200)).is_ok())
        .unwrap_or(false)
}

#[cfg(unix)]
fn is_unix_sock_alive(path: &str) -> bool {
    UnixStream::connect(path).is_ok()
}

#[cfg(not(unix))]
fn is_unix_sock_alive(_path: &str) -> bool {
    false
}

fn find_sibling_bin(name: &str) -> String {
    if let Ok(exe) = env::current_exe() {
        if let Some(dir) = exe.parent() {
            let candidate = dir.join(name);
            if candidate.exists() {
                return candidate.to_string_lossy().to_string();
            }
        }
    }
    name.to_string()
}

fn maybe_start_on_demand_agent(auth_sock: &str) -> OnDemandAgentGuard {
    let mut guard = OnDemandAgentGuard {
        agent: None,
        signer: None,
    };
    if is_unix_sock_alive(auth_sock) {
        return guard;
    }

    let ble_mode = env::var("HUMBLED_BLE_MODE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    let signer_addr =
        env::var("HUMBLED_SIGNER_ADDR").unwrap_or_else(|_| "127.0.0.1:44555".to_string());
    let http_addr =
        env::var("HUMBLED_LOCAL_SERVER").unwrap_or_else(|_| "127.0.0.1:9999".to_string());

    if !ble_mode && !is_tcp_open(&signer_addr) {
        let signer_bin = find_sibling_bin("humbled-signer");
        if let Ok(child) = Command::new(&signer_bin)
            .args(["--listen", &signer_addr, "--hardware", "--no-totp"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            guard.signer = Some(child);
            let deadline = Instant::now() + Duration::from_secs(3);
            while Instant::now() < deadline && !is_tcp_open(&signer_addr) {
                thread::sleep(Duration::from_millis(80));
            }
        }
    }

    let agent_bin = find_sibling_bin("humbled-agent");
    let mut cmd = Command::new(&agent_bin);
    if ble_mode {
        cmd.arg("--ble");
    } else {
        cmd.args(["--signer", &signer_addr]);
    }
    #[cfg(unix)]
    cmd.args(["--socket", auth_sock]);
    cmd.args([
        "--http-listen",
        &http_addr,
        "--web-ui",
        &format!("http://{http_addr}"),
    ]);
    if let Ok(web_dir) = env::var("HUMBLED_WEB_DIR") {
        if !web_dir.trim().is_empty() {
            cmd.args(["--web-dir", &web_dir]);
        }
    } else if std::path::Path::new("apps/web2/build").is_dir() {
        cmd.args(["--web-dir", "apps/web2/build"]);
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    if let Ok(child) = cmd.spawn() {
        guard.agent = Some(child);
        let deadline = Instant::now() + Duration::from_secs(3);
        while Instant::now() < deadline && !is_unix_sock_alive(auth_sock) {
            thread::sleep(Duration::from_millis(80));
        }
        eprintln!("[humbled] Started on-demand SSH agent ({auth_sock}); will stop cleanly when SSH exits.");
    }

    guard
}

fn run_ssh_with_inline_prompt(args: &[String]) -> i32 {
    let start_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let ssh_bin = if cfg!(windows) { "ssh.exe" } else { "ssh" };
    // Always target Humbled's own agent socket rather than inheriting macOS launchd's ssh-agent socket.
    let auth_sock = default_auth_sock();

    let _on_demand_guard = maybe_start_on_demand_agent(&auth_sock);

    let mut cmd = Command::new(ssh_bin);
    cmd.args(args)
        .env("SSH_AUTH_SOCK", &auth_sock)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit());

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("[humbled] Failed to invoke `{ssh_bin}`: {e}");
            return 1;
        }
    };

    let done = Arc::new(AtomicBool::new(false));
    let done_clone = Arc::clone(&done);

    let watcher = thread::spawn(move || {
        let mut last_printed_session = String::new();
        while !done_clone.load(Ordering::Relaxed) {
            if let Some(sess) = read_latest_session() {
                if sess.status == "pending"
                    && sess.timestamp + 2 >= start_epoch
                    && !sess.session_id.is_empty()
                    && sess.session_id != last_printed_session
                {
                    last_printed_session = sess.session_id.clone();
                    print_device_instructions(&sess);
                }
            }
            thread::sleep(Duration::from_millis(200));
        }
    });

    let status = child.wait();
    done.store(true, Ordering::Relaxed);
    let _ = watcher.join();

    match status {
        Ok(s) => s.code().unwrap_or(1),
        Err(e) => {
            eprintln!("[humbled] Error waiting for ssh: {e}");
            1
        }
    }
}

fn submit_paste_string(raw: &str) -> i32 {
    use std::io::{Read, Write};
    use std::net::TcpStream;

    let paste = raw.trim();
    if paste.is_empty() {
        eprintln!("[humbled] Error: empty paste string. Usage: humbled paste <HMBL1:...>");
        return 1;
    }

    let addr = env::var("HUMBLED_LOCAL_SERVER").unwrap_or_else(|_| "127.0.0.1:9999".to_string());
    let addr = addr
        .trim()
        .trim_start_matches("http://")
        .trim_start_matches("https://")
        .trim_end_matches('/')
        .to_string();

    let body = serde_json::json!({ "paste": paste }).to_string();
    let req = format!(
        "POST /api/v1.1/paste HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );

    let mut stream = match TcpStream::connect(&addr) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("[humbled] Failed to connect to local agent server at {addr}: {e}");
            return 1;
        }
    };

    if let Err(e) = stream.write_all(req.as_bytes()) {
        eprintln!("[humbled] Failed to send paste payload: {e}");
        return 1;
    }

    let mut resp = String::new();
    let _ = stream.read_to_string(&mut resp);
    let (head, resp_body) = resp.split_once("\r\n\r\n").unwrap_or((&resp, ""));
    let ok_status = head.lines().next().unwrap_or("").contains(" 200 ");

    if ok_status {
        println!("[humbled] Paste signature accepted and verified by agent.");
        0
    } else {
        eprintln!(
            "[humbled] Agent rejected paste string: {}",
            resp_body.trim()
        );
        1
    }
}

fn humbled_home_dir() -> PathBuf {
    let home = env::var("USERPROFILE")
        .or_else(|_| env::var("HOME"))
        .unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".humbled")
}

fn daemon_pid_file() -> PathBuf {
    humbled_home_dir().join("daemon.pids")
}

fn detect_dabao_serial_port() -> Option<String> {
    #[cfg(target_os = "macos")]
    let prefixes = ["/dev/cu.usbmodem"];
    #[cfg(target_os = "linux")]
    let prefixes = ["/dev/ttyACM"];
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    let prefixes: [&str; 0] = [];

    for prefix in prefixes {
        if let Some(dir) = std::path::Path::new(prefix).parent() {
            let file_prefix = std::path::Path::new(prefix)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("");
            if let Ok(entries) = std::fs::read_dir(dir) {
                let mut matches: Vec<String> = entries
                    .flatten()
                    .filter_map(|e| {
                        let name = e.file_name().to_string_lossy().to_string();
                        if name.starts_with(file_prefix) {
                            Some(e.path().to_string_lossy().to_string())
                        } else {
                            None
                        }
                    })
                    .collect();
                matches.sort();
                if let Some(first) = matches.into_iter().next() {
                    return Some(first);
                }
            }
        }
    }
    None
}

fn wait_for_tcp(addr: &str, timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    let Ok(sock_addr) = addr.parse::<SocketAddr>() else {
        return false;
    };
    while Instant::now() < deadline {
        if TcpStream::connect_timeout(&sock_addr, Duration::from_millis(200)).is_ok() {
            return true;
        }
        thread::sleep(Duration::from_millis(150));
    }
    false
}

fn kill_pid(pid: u32) {
    #[cfg(unix)]
    {
        let _ = Command::new("kill")
            .args(["-TERM", &pid.to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(windows)]
    {
        let _ = Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/F"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

fn is_pid_alive(pid: u32) -> bool {
    #[cfg(unix)]
    {
        Command::new("kill")
            .args(["-0", &pid.to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        let _ = pid;
        false
    }
}

fn stop_stack(_args: &[String]) -> i32 {
    let pid_file = daemon_pid_file();
    let mut stopped_any = false;

    if let Ok(raw) = std::fs::read_to_string(&pid_file) {
        for line in raw.lines() {
            if let Ok(pid) = line.trim().parse::<u32>() {
                kill_pid(pid);
                stopped_any = true;
            }
        }
        let _ = std::fs::remove_file(&pid_file);
    }

    #[cfg(unix)]
    {
        for proc_name in ["humbled-agent", "humbled-signer"] {
            if let Ok(st) = Command::new("pkill")
                .args(["-f", proc_name])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
            {
                if st.success() {
                    stopped_any = true;
                }
            }
        }
        let sock = default_auth_sock();
        if std::path::Path::new(&sock).exists() {
            let _ = std::fs::remove_file(&sock);
        }
    }

    if stopped_any {
        println!("[humbled] Stopped Humbled daemon (signer + agent).");
    } else {
        println!("[humbled] No running Humbled daemon found.");
    }
    0
}

fn resolve_web_ui_url(http_addr: &str, offline_mode: bool) -> String {
    let local_url = format!("http://{}", http_addr);
    if offline_mode {
        return local_url;
    }
    let candidate = env::var("HUMBLED_APP_URL")
        .unwrap_or_default()
        .trim()
        .trim_end_matches('/')
        .to_string();
    if candidate.is_empty() || candidate == local_url {
        return local_url;
    }

    // Quick 1.5s TCP reachability probe on APP_URL host:port
    let (default_port, rest) = if let Some(r) = candidate.strip_prefix("https://") {
        (443u16, r)
    } else if let Some(r) = candidate.strip_prefix("http://") {
        (80u16, r)
    } else {
        return local_url;
    };
    let host_port = rest.split('/').next().unwrap_or("");
    let (host, port) = if let Some((h, p)) = host_port.rsplit_once(':') {
        (h, p.parse::<u16>().unwrap_or(default_port))
    } else {
        (host_port, default_port)
    };

    use std::net::{TcpStream, ToSocketAddrs};
    let reachable = (host, port)
        .to_socket_addrs()
        .ok()
        .and_then(|mut addrs| addrs.next())
        .map(|addr| TcpStream::connect_timeout(&addr, Duration::from_millis(1500)).is_ok())
        .unwrap_or(false);

    if reachable {
        println!("[humbled] Using APP_URL: {}", candidate);
        candidate
    } else {
        println!(
            "[humbled] APP_URL ({}) unreachable/slow — falling back to local offline UI ({})",
            candidate, local_url
        );
        local_url
    }
}

fn start_stack(args: &[String], daemonize: bool, allow_simulator: bool) -> i32 {
    let mut signer_addr = "127.0.0.1:44555".to_string();
    let mut http_addr = "127.0.0.1:44556".to_string();
    let mut http_addr_explicit = false;
    let mut sock_path = default_auth_sock();
    let mut ble_mode = false;
    let mut skip_1p = false;
    let mut use_totp = false;
    let mut offline_mode = false;
    let mut daemon_flag = daemonize;
    let mut serial_override: Option<String> = None;
    let mut pubkey_override: Option<String> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--ble" => ble_mode = true,
            "--daemon" | "-d" => daemon_flag = true,
            "--skip-1p" => skip_1p = true,
            "--totp" => use_totp = true,
            "--offline" => offline_mode = true,
            "--signer" | "-s" => {
                if i + 1 < args.len() {
                    signer_addr = args[i + 1].clone();
                    i += 1;
                }
            }
            "--http-listen" | "-H" => {
                if i + 1 < args.len() {
                    http_addr = args[i + 1].clone();
                    http_addr_explicit = true;
                    i += 1;
                }
            }
            "--socket" | "-S" => {
                if i + 1 < args.len() {
                    sock_path = args[i + 1].clone();
                    i += 1;
                }
            }
            "--serial" => {
                if i + 1 < args.len() {
                    serial_override = Some(args[i + 1].clone());
                    i += 1;
                }
            }
            "--pubkey" if i + 1 < args.len() => {
                pubkey_override = Some(args[i + 1].clone());
                i += 1;
            }
            _ => {}
        }
        i += 1;
    }

    if ble_mode && !http_addr_explicit {
        http_addr = "127.0.0.1:44557".to_string();
    }

    // Stop any previous daemon cleanly before starting (foreground or background)
    {
        let pid_file = daemon_pid_file();
        if let Ok(raw) = std::fs::read_to_string(&pid_file) {
            let alive = raw
                .lines()
                .filter_map(|l| l.trim().parse::<u32>().ok())
                .any(is_pid_alive);
            if alive {
                eprintln!("[humbled] Existing daemon is running; stopping it cleanly...");
                let _ = stop_stack(&[]);
                thread::sleep(Duration::from_millis(300));
            }
        }
    }

    let signer_bin = find_sibling_bin("humbled-signer");
    let agent_bin = find_sibling_bin("humbled-agent");

    let mut signer_args = vec!["--listen".to_string(), signer_addr.clone()];
    if !use_totp {
        signer_args.push("--no-totp".to_string());
    }
    if allow_simulator {
        println!("[humbled] Starting DEV Baochip Simulator (DabaoEnclave software mode — not for production keys).");
    } else if let Some(ref pk) = pubkey_override {
        if !ble_mode {
            eprintln!(
                "[humbled] ERROR: `--pubkey` requires `--ble` in production `start`/`daemon` mode."
            );
            eprintln!("[humbled] For local development without hardware, run `humbled simulator`.");
            return 1;
        }
        signer_args.push("--pubkey".to_string());
        signer_args.push(pk.clone());
    } else if let Some(ref port) = serial_override {
        signer_args.push("--serial".to_string());
        signer_args.push(port.clone());
    } else if env::var("HUMBLED_DABAO_EMU").is_ok() {
        println!("[humbled] Using Xous hosted-mode Dabao HID bridge (HUMBLED_DABAO_EMU)");
        signer_args.push("--serial".to_string());
        signer_args.push("hid".to_string());
    } else if let Some(auto_port) = detect_dabao_serial_port() {
        println!(
            "[humbled] Detected Baochip Dabao ({}) — preferring USB HID with serial fallback",
            auto_port
        );
        signer_args.push("--serial".to_string());
        signer_args.push("auto".to_string());
    } else if ble_mode {
        let mut discovered_pub: Option<String> = None;
        if let Ok(home) = env::var("USERPROFILE").or_else(|_| env::var("HOME")) {
            let candidates = [
                PathBuf::from(&home).join(".ssh").join("humbled.pub"),
                PathBuf::from(&home)
                    .join(".humbled")
                    .join("keys")
                    .join("humbled.pub"),
                PathBuf::from(&home)
                    .join(".humbled")
                    .join("keys")
                    .join("default.pub"),
            ];
            for cand in candidates {
                if cand.is_file() {
                    discovered_pub = Some(cand.to_string_lossy().to_string());
                    break;
                }
            }
        }
        if let Some(pk) = discovered_pub {
            println!(
                "[humbled] BLE-only mode active (pubkey: {pk} — private key stays on Baochip)."
            );
            println!("[humbled] Pair Humbled-ESP32-BLE in Chrome at http://{http_addr}/ or https://app.humbled.ideomind.org/");
            signer_args.push("--pubkey".to_string());
            signer_args.push(pk);
        } else {
            eprintln!(
                "[humbled] ERROR: No public key found at ~/.ssh/humbled.pub for BLE-only mode."
            );
            eprintln!("[humbled] To finish setup:");
            eprintln!("  1. Open https://app.humbled.ideomind.org/onboarding (or connect Baochip via USB-C)");
            eprintln!("  2. Download `humbled.pub` and place it at ~/.ssh/humbled.pub");
            eprintln!(
                "  3. Re-run `humbled start --ble` (or pass `--ble --pubkey <PATH_TO_KEY.pub>`)"
            );
            return 1;
        }
    } else {
        eprintln!("[humbled] ERROR: No physical Baochip Dabao detected over USB-C.");
        eprintln!("[humbled] Refusing to fall back to a software key in `start`/`daemon` mode.");
        eprintln!("[humbled] Options:");
        eprintln!("  1. Connect Baochip Dabao over USB-C (or pass `--serial <PORT>`)");
        eprintln!("  2. For BLE-only mode without USB, pass `--ble --pubkey <PATH_TO_KEY.pub>`");
        eprintln!("  3. For local dev/prototyping, run `humbled simulator` (or `humbled simulator --daemon`)");
        return 1;
    }

    let web_ui_url = resolve_web_ui_url(&http_addr, offline_mode);
    let mut agent_args = vec![
        "--signer".to_string(),
        signer_addr.clone(),
        "--socket".to_string(),
        sock_path.clone(),
        "--http-listen".to_string(),
        http_addr.clone(),
        "--web-ui".to_string(),
        web_ui_url.clone(),
    ];
    if ble_mode {
        agent_args.push("--ble".to_string());
        agent_args.push("--app-origin".to_string());
        agent_args.push(web_ui_url);
    }
    if skip_1p {
        agent_args.push("--skip-1p".to_string());
    }

    let log_dir = humbled_home_dir().join("logs");
    if daemon_flag {
        let _ = std::fs::create_dir_all(&log_dir);
    }

    let mut signer_cmd = Command::new(&signer_bin);
    signer_cmd.args(&signer_args);
    if daemon_flag {
        let log_file = std::fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(log_dir.join("signer.log"));
        if let Ok(f) = log_file {
            if let Ok(f_err) = f.try_clone() {
                signer_cmd.stdout(Stdio::from(f)).stderr(Stdio::from(f_err));
            }
        }
        signer_cmd.stdin(Stdio::null());
    } else {
        signer_cmd
            .stdin(Stdio::null())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit());
    }

    let mut signer_child: Child = match signer_cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("[humbled] Failed to start {}: {e}", signer_bin);
            return 1;
        }
    };

    if !wait_for_tcp(&signer_addr, Duration::from_secs(6)) {
        eprintln!("[humbled] Timed out waiting for signer on {}", signer_addr);
        let _ = signer_child.kill();
        return 1;
    }

    let mut agent_cmd = Command::new(&agent_bin);
    agent_cmd.args(&agent_args);
    if daemon_flag {
        let log_file = std::fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(log_dir.join("agent.log"));
        if let Ok(f) = log_file {
            if let Ok(f_err) = f.try_clone() {
                agent_cmd.stdout(Stdio::from(f)).stderr(Stdio::from(f_err));
            }
        }
        agent_cmd.stdin(Stdio::null());
    } else {
        agent_cmd
            .stdin(Stdio::inherit())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit());
    }

    let _ = std::fs::remove_file(&sock_path);

    let mut agent_child: Child = match agent_cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("[humbled] Failed to start {}: {e}", agent_bin);
            let _ = signer_child.kill();
            return 1;
        }
    };

    if daemon_flag {
        // Wait briefly for Unix SSH socket and HTTP bridge to accept connections
        let deadline = Instant::now() + Duration::from_secs(6);
        while Instant::now() < deadline {
            // Check if agent died early (e.g., socket already in use)
            match agent_child.try_wait() {
                Ok(Some(status)) => {
                    eprintln!("[humbled] Agent process exited unexpectedly: {}", status);
                    eprintln!("[humbled] Check if socket {} is already in use.", sock_path);
                    eprintln!(
                        "[humbled] Run 'humbled stop' first or check logs at {}.",
                        log_dir.display()
                    );
                    let _ = signer_child.kill();
                    return 1;
                }
                Ok(None) => {} // Still running
                Err(e) => {
                    eprintln!("[humbled] Failed to check agent status: {e}");
                }
            }

            #[cfg(unix)]
            let sock_ready = UnixStream::connect(&sock_path).is_ok();
            #[cfg(not(unix))]
            let sock_ready = true;
            if sock_ready && wait_for_tcp(&http_addr, Duration::from_millis(200)) {
                break;
            }
            thread::sleep(Duration::from_millis(150));
        }

        let _ = std::fs::create_dir_all(humbled_home_dir());
        let pids = format!("{}\n{}\n", signer_child.id(), agent_child.id());
        let _ = std::fs::write(daemon_pid_file(), pids);

        println!("[humbled] Daemon started in background.");
        println!(
            "  Signer PID : {} (log: {})",
            signer_child.id(),
            log_dir.join("signer.log").display()
        );
        println!(
            "  Agent PID  : {} (log: {})",
            agent_child.id(),
            log_dir.join("agent.log").display()
        );
        println!("  SSH Socket : {}", sock_path);
        println!("  Web UI     : http://{}/", http_addr);
        println!();
        println!("Run `ssh humbled` or `humbled ssh <host>`, and `humbled stop` to stop.");
        return 0;
    }

    println!("[humbled] Foreground stack running (Ctrl+C to stop)...");
    let status = agent_child.wait();
    let _ = signer_child.kill();
    let _ = signer_child.wait();
    status.map(|s| s.code().unwrap_or(0)).unwrap_or(1)
}

fn print_daemon_status() {
    let pid_file = daemon_pid_file();
    let mut alive_pids = Vec::new();
    if let Ok(raw) = std::fs::read_to_string(&pid_file) {
        for line in raw.lines() {
            if let Ok(pid) = line.trim().parse::<u32>() {
                if is_pid_alive(pid) {
                    alive_pids.push(pid);
                }
            }
        }
    }
    let sock = default_auth_sock();
    let sock_exists = std::path::Path::new(&sock).exists();
    if !alive_pids.is_empty() || sock_exists {
        println!(
            "[humbled] Daemon: RUNNING (PIDs: {:?}, socket: {})",
            alive_pids, sock
        );
    } else {
        println!("[humbled] Daemon: STOPPED (run `humbled start` or `humbled daemon`)");
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let invoked_name = env::args().next().unwrap_or_default().to_ascii_lowercase();

    if invoked_name.contains("askpass") {
        if let Some(sess) = read_latest_session() {
            if sess.status == "pending" {
                print_device_instructions(&sess);
            }
        }
        return;
    }

    match args.first().map(|s| s.as_str()) {
        Some("--version") | Some("-V") => {
            println!("humbled {VERSION}");
        }
        Some("start") => {
            let code = start_stack(&args[1..], false, false);
            std::process::exit(code);
        }
        Some("daemon") => {
            let code = start_stack(&args[1..], true, false);
            std::process::exit(code);
        }
        Some("simulator") | Some("sim") => {
            let code = start_stack(&args[1..], false, true);
            std::process::exit(code);
        }
        Some("stop") => {
            let code = stop_stack(&args[1..]);
            std::process::exit(code);
        }
        Some("ssh") => {
            let code = run_ssh_with_inline_prompt(&args[1..]);
            std::process::exit(code);
        }
        Some("code") | Some("status") => {
            print_daemon_status();
            if let Some(sess) = read_latest_session() {
                if sess.status == "pending" {
                    print_device_instructions(&sess);
                } else {
                    println!(
                        "Last Humbled session {} status: {}",
                        sess.session_id, sess.status
                    );
                }
            } else {
                println!("No active Humbled authorization session found.");
            }
        }
        Some("askpass") => {
            if let Some(sess) = read_latest_session() {
                if sess.status == "pending" {
                    print_device_instructions(&sess);
                }
            }
        }
        Some("paste") => {
            let mut paste_input = args.get(1).cloned().unwrap_or_default();
            if paste_input.trim().is_empty() {
                use std::io::Read;
                let _ = std::io::stdin().read_to_string(&mut paste_input);
            }
            let code = submit_paste_string(&paste_input);
            std::process::exit(code);
        }
        Some("--help") | Some("-h") | None => {
            println!("Humbled CLI {VERSION}");
            println!();
            println!("Usage:");
            println!("  humbled start [opts]        Run hardware signer + SSH agent in foreground (USB-C or --ble --pubkey)");
            println!("  humbled daemon [opts]       Run hardware signer + SSH agent in background (~/.humbled/logs/)");
            println!("  humbled simulator [opts]    Run DEV Baochip simulator (DabaoEnclave) for fast prototyping (add --daemon)");
            println!("  humbled stop [--daemon]     Stop background Humbled daemon/simulator & clean up SSH socket");
            println!("  humbled status              Show daemon/simulator status and any pending authorization code");
            println!("  humbled ssh <ssh-args...>   Run OpenSSH and print the one-time 6-digit device code inline");
            println!("  humbled code                Show the active pending 6-digit device code & /oauth/device URL");
            println!("  humbled paste <HMBL1:...>   Submit a fallback paste signature to the local Humbled agent");
            println!("  humbled askpass             SSH_ASKPASS hook to display pending device instructions");
            println!();
            println!("Start / Daemon / Simulator options:");
            println!(
                "  --daemon, -d                (simulator) Run Baochip simulator in background"
            );
            println!("  --ble                       Enable v1.1.0 BLE browser signing flow (HTTP bridge on 127.0.0.1:44557)");
            println!("  --http-listen, -H <ADDR>    Web UI / API listen address (default: 127.0.0.1:44556, or 44557 with --ble)");
            println!("  --offline                   Force local offline web2 UI (skip APP_URL reachability probe)");
            println!("  --socket, -S <PATH>         Unix SSH_AUTH_SOCK path (default: /tmp/humbled-ssh-agent.sock)");
            println!(
                "  --serial <PORT>             Baochip Dabao serial port (default: auto-detect)"
            );
            println!("  --pubkey <PATH>             Public-key-only .pub path (for unplugged BLE-only mode)");
            println!("  --skip-1p                   Skip 1P* challenge in BLE dev mode (or SKIP_1P_PROTOCOL=1)");
        }
        Some(_) => {
            // Convenience: `humbled humbled-target` behaves like `humbled ssh humbled-target`
            let code = run_ssh_with_inline_prompt(&args);
            std::process::exit(code);
        }
    }
}
