//! Humbled Terminal Plugin & SSH Helper (`humbled`)
//!
//! Displays the single-use 6-digit device authorization code and `/oauth/device`
//! instructions directly inside the user's `ssh` terminal session, and acts as
//! an `SSH_ASKPASS` / status helper when configured with stock OpenSSH.

use std::env;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Deserialize;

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

fn run_ssh_with_inline_prompt(args: &[String]) -> i32 {
    let start_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let ssh_bin = if cfg!(windows) { "ssh.exe" } else { "ssh" };
    let auth_sock = env::var("SSH_AUTH_SOCK")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(default_auth_sock);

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
        Some("ssh") => {
            let code = run_ssh_with_inline_prompt(&args[1..]);
            std::process::exit(code);
        }
        Some("code") | Some("status") => {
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
            println!("Humbled SSH Terminal Helper");
            println!();
            println!("Usage:");
            println!("  humbled ssh <ssh-args...>   Run OpenSSH and print the one-time 6-digit device code inline");
            println!("  humbled code                Show the active pending 6-digit device code & /oauth/device URL");
            println!("  humbled paste <HMBL1:...>   Submit a fallback paste signature to the local Humbled agent");
            println!("  humbled askpass             SSH_ASKPASS hook to display pending device instructions");
        }
        Some(_) => {
            // Convenience: `humbled humbled-target` behaves like `humbled ssh humbled-target`
            let code = run_ssh_with_inline_prompt(&args);
            std::process::exit(code);
        }
    }
}
