//! Humbled v1.1.0 Acceptance Tests (PRD Section 7)

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::time::Duration;

use data_encoding::BASE64;
use ed25519_dalek::{Signer, SigningKey};
use humbled_agent::http_bridge::{start_http_bridge, HttpBridgeConfig, TransportMode};
use humbled_agent::v11_ble::{
    build_redacted_sign_url, build_sign_fragment_url, build_sign_fragment_url_with_port,
    decode_and_verify_paste_string, encode_paste_string, generate_req_id,
    verify_ssh_ed25519_signature, PendingSignRegistry, SubmitError, DEFAULT_APP_ORIGIN,
};
use humbled_agent::{AgentBackend, HostedBackend};
use humbled_protocol::encode_ed25519_public_wire;
use humbled_protocol::encode_ed25519_signature_wire;
use sha2::{Digest, Sha256};

fn make_test_keypair(seed_byte: u8) -> (SigningKey, Vec<u8>) {
    let sk = SigningKey::from_bytes(&[seed_byte; 32]);
    let wire_pk = encode_ed25519_public_wire(sk.verifying_key().as_bytes());
    (sk, wire_pk)
}

#[test]
fn test_v11_token_single_use_and_ed25519_verification() {
    let (sk, wire_pk) = make_test_keypair(0x11);
    let data = b"ssh-session-id-and-payload";
    let sig_wire = encode_ed25519_signature_wire(&sk.sign(data).to_bytes());

    let registry = PendingSignRegistry::new();
    let token = registry
        .begin(
            "req-0001".into(),
            "SHA256:test".into(),
            wire_pk.clone(),
            data.to_vec(),
            Duration::from_secs(30),
        )
        .expect("begin pending");

    // Wrong token rejected
    assert_eq!(
        registry.submit_with_token("req-0001", "wrong-token", sig_wire.clone()),
        Err(SubmitError::TokenInvalidOrReused)
    );

    // Valid token + valid signature accepted
    registry
        .submit_with_token("req-0001", &token, sig_wire.clone())
        .expect("valid submit");
    assert_eq!(
        registry.take_verified_signature("req-0001"),
        Some(sig_wire.clone())
    );

    // Reused token rejected
    assert_eq!(
        registry.submit_with_token("req-0001", &token, sig_wire),
        Err(SubmitError::TokenInvalidOrReused)
    );
}

#[test]
fn test_v11_invalid_signature_rejected() {
    let (sk, wire_pk) = make_test_keypair(0x22);
    let data = b"exact-ssh-payload";
    let bad_sig_wire = encode_ed25519_signature_wire(&sk.sign(b"different-payload").to_bytes());

    let registry = PendingSignRegistry::new();
    let token = registry
        .begin(
            "req-0002".into(),
            "SHA256:test".into(),
            wire_pk.clone(),
            data.to_vec(),
            Duration::from_secs(30),
        )
        .unwrap();

    let res = registry.submit_with_token("req-0002", &token, bad_sig_wire.clone());
    assert!(matches!(res, Err(SubmitError::InvalidSignature(_))));
    assert!(verify_ssh_ed25519_signature(&wire_pk, data, &bad_sig_wire).is_err());
}

#[test]
fn test_v11_expired_token_rejected() {
    let (sk, wire_pk) = make_test_keypair(0x33);
    let data = b"payload";
    let sig_wire = encode_ed25519_signature_wire(&sk.sign(data).to_bytes());

    let registry = PendingSignRegistry::new();
    let token = registry
        .begin(
            "req-0003".into(),
            "SHA256:test".into(),
            wire_pk,
            data.to_vec(),
            Duration::from_millis(10),
        )
        .unwrap();

    std::thread::sleep(Duration::from_millis(25));
    assert_eq!(
        registry.submit_with_token("req-0003", &token, sig_wire),
        Err(SubmitError::Expired)
    );
}

#[test]
fn test_v11_paste_fallback_roundtrip_and_wrong_request_rejection() {
    let (sk, wire_pk) = make_test_keypair(0x44);
    let data = b"git-over-ssh-payload";
    let sig_wire = encode_ed25519_signature_wire(&sk.sign(data).to_bytes());

    let paste = encode_paste_string("req-0004", &sig_wire);
    assert!(paste.starts_with("HMBL1:"));
    let decoded = decode_and_verify_paste_string(&paste).expect("valid paste");
    assert_eq!(decoded.req_id, "req-0004");

    let registry = PendingSignRegistry::new();
    let _token = registry
        .begin(
            "req-0004".into(),
            "SHA256:test".into(),
            wire_pk,
            data.to_vec(),
            Duration::from_secs(30),
        )
        .unwrap();

    // Wrong-request paste rejected
    let wrong_paste = encode_paste_string("req-other", &sig_wire);
    assert_eq!(
        registry.submit_paste(&wrong_paste),
        Err(SubmitError::RequestMismatch)
    );

    // Matching paste accepted & verified
    assert_eq!(registry.submit_paste(&paste), Ok("req-0004".to_string()));
    assert_eq!(registry.take_verified_signature("req-0004"), Some(sig_wire));
}

#[test]
fn test_v11_single_pending_request_busy_and_clear_on_disconnect() {
    let (_sk, wire_pk) = make_test_keypair(0x55);
    let registry = PendingSignRegistry::new();

    let _tok1 = registry
        .begin(
            "req-1".into(),
            "SHA256:k".into(),
            wire_pk.clone(),
            b"d1".to_vec(),
            Duration::from_secs(30),
        )
        .unwrap();

    // Second concurrent request gets Busy (AG-03)
    assert_eq!(
        registry.begin(
            "req-2".into(),
            "SHA256:k".into(),
            wire_pk.clone(),
            b"d2".to_vec(),
            Duration::from_secs(30),
        ),
        Err(SubmitError::Busy)
    );

    // Client disconnect clears pending state (AG-09)
    registry.clear("req-1");
    assert!(registry
        .begin(
            "req-2".into(),
            "SHA256:k".into(),
            wire_pk,
            b"d2".to_vec(),
            Duration::from_secs(30),
        )
        .is_ok());
}

#[test]
fn test_v11_local_server_origin_check_and_fragment_url() {
    let url = build_sign_fragment_url(DEFAULT_APP_ORIGIN, "req-abc", "tok-xyz");
    assert_eq!(
        url,
        "https://app.humbled.ideomind.org/sign#req=req-abc&tok=tok-xyz"
    );

    let probe = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = probe.local_addr().unwrap().port();
    drop(probe);
    let addr = format!("127.0.0.1:{port}");

    let (sk, wire_pk) = make_test_keypair(0x66);
    let data = b"live-http-test";
    let sig_wire = encode_ed25519_signature_wire(&sk.sign(data).to_bytes());
    let sig_b64 = BASE64.encode(&sig_wire);

    let registry = PendingSignRegistry::new();
    let token = registry
        .begin(
            "req-http".into(),
            "SHA256:http".into(),
            wire_pk,
            data.to_vec(),
            Duration::from_secs(30),
        )
        .unwrap();

    start_http_bridge(HttpBridgeConfig {
        listen_addr: addr.clone(),
        signer_addr: "127.0.0.1:44555".into(),
        pipe_or_socket: "test".into(),
        web_dir: PathBuf::from("apps/web2/build"),
        totp_config: None,
        transport_mode: TransportMode::Both,
        transport_locked: false,
        app_origin: DEFAULT_APP_ORIGIN.into(),
        pending_registry: registry.clone(),
    })
    .expect("start http bridge");

    std::thread::sleep(Duration::from_millis(50));

    let body = serde_json::json!({
        "req_id": "req-http",
        "token": token,
        "signature_b64": sig_b64,
    })
    .to_string();

    // 1. Disallowed origin must get 403 Forbidden
    let mut s1 = TcpStream::connect(&addr).unwrap();
    let req1 = format!(
        "POST /api/v1.1/sign-result HTTP/1.1\r\nHost: {addr}\r\nOrigin: https://evil.example\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    s1.write_all(req1.as_bytes()).unwrap();
    let mut resp1 = String::new();
    s1.read_to_string(&mut resp1).unwrap();
    assert!(
        resp1.starts_with("HTTP/1.1 403"),
        "expected 403, got: {resp1}"
    );

    // 2. Exact allowed origin (https://app.humbled.ideomind.org) succeeds with 200 OK
    let mut s2 = TcpStream::connect(&addr).unwrap();
    let req2 = format!(
        "POST /api/v1.1/sign-result HTTP/1.1\r\nHost: {addr}\r\nOrigin: https://app.humbled.ideomind.org\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    s2.write_all(req2.as_bytes()).unwrap();
    let mut resp2 = String::new();
    s2.read_to_string(&mut resp2).unwrap();
    assert!(
        resp2.starts_with("HTTP/1.1 200"),
        "expected 200, got: {resp2}"
    );
    assert!(resp2.contains("Access-Control-Allow-Origin: https://app.humbled.ideomind.org"));
    assert_eq!(registry.take_verified_signature("req-http"), Some(sig_wire));
}

#[test]
fn test_v11_128bit_req_id_port_urls_and_redaction() {
    let r1 = generate_req_id();
    let r2 = generate_req_id();
    assert_ne!(r1, r2);
    assert!(r1.starts_with("req-"));
    assert_eq!(r1.len(), 36); // "req-" + 32 hex chars = 128 bits

    let custom_url =
        build_sign_fragment_url_with_port(DEFAULT_APP_ORIGIN, &r1, "secret-tok", 45123);
    assert_eq!(
        custom_url,
        format!("{DEFAULT_APP_ORIGIN}/sign#req={r1}&tok=secret-tok&port=45123")
    );

    let default_url =
        build_sign_fragment_url_with_port(DEFAULT_APP_ORIGIN, &r1, "secret-tok", 9999);
    assert_eq!(
        default_url,
        format!("{DEFAULT_APP_ORIGIN}/sign#req={r1}&tok=secret-tok")
    );

    let redacted = build_redacted_sign_url(DEFAULT_APP_ORIGIN, &r1);
    assert!(!redacted.contains("secret-tok"));
    assert!(!redacted.contains("tok="));
    assert_eq!(redacted, format!("{DEFAULT_APP_ORIGIN}/sign#req={r1}"));
}

#[test]
fn test_v11_pending_endpoint_delivers_payload_and_digest() {
    let probe = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = probe.local_addr().unwrap().port();
    drop(probe);
    let addr = format!("127.0.0.1:{port}");

    let (_sk, wire_pk) = make_test_keypair(0x77);
    let data = b"ssh-transcript-bytes-for-ble-relay";
    let expected_digest = hex::encode(Sha256::digest(data));
    let expected_b64 = BASE64.encode(data);

    let registry = PendingSignRegistry::new();
    let req_id = generate_req_id();
    let _token = registry
        .begin(
            req_id.clone(),
            "SHA256:ble".into(),
            wire_pk,
            data.to_vec(),
            Duration::from_secs(30),
        )
        .unwrap();

    start_http_bridge(HttpBridgeConfig {
        listen_addr: addr.clone(),
        signer_addr: "127.0.0.1:44555".into(),
        pipe_or_socket: "test".into(),
        web_dir: PathBuf::from("apps/web2/build"),
        totp_config: None,
        transport_mode: TransportMode::Both,
        transport_locked: false,
        app_origin: DEFAULT_APP_ORIGIN.into(),
        pending_registry: registry,
    })
    .unwrap();
    std::thread::sleep(Duration::from_millis(50));

    // Wrong origin rejected
    let mut bad = TcpStream::connect(&addr).unwrap();
    let req_bad = format!(
        "GET /api/v1.1/pending?req={req_id} HTTP/1.1\r\nHost: {addr}\r\nOrigin: https://evil.example\r\nConnection: close\r\n\r\n"
    );
    bad.write_all(req_bad.as_bytes()).unwrap();
    let mut resp_bad = String::new();
    bad.read_to_string(&mut resp_bad).unwrap();
    assert!(resp_bad.starts_with("HTTP/1.1 403"));

    // Allowed origin receives payload_digest & data_to_sign_b64 without tok
    let mut ok = TcpStream::connect(&addr).unwrap();
    let req_ok = format!(
        "GET /api/v1.1/pending?req={req_id} HTTP/1.1\r\nHost: {addr}\r\nOrigin: {DEFAULT_APP_ORIGIN}\r\nConnection: close\r\n\r\n"
    );
    ok.write_all(req_ok.as_bytes()).unwrap();
    let mut resp_ok = String::new();
    ok.read_to_string(&mut resp_ok).unwrap();
    assert!(resp_ok.starts_with("HTTP/1.1 200"));
    assert!(resp_ok.contains(&expected_digest));
    assert!(resp_ok.contains(&expected_b64));
}

#[test]
fn test_v11_pure_ble_backend_without_local_signer() {
    let (sk, wire_pk) = make_test_keypair(0x88);
    let data = b"pure-ble-signing-payload";
    let expected_sig = encode_ed25519_signature_wire(&sk.sign(data).to_bytes());

    let tmp_dir = std::env::temp_dir().join(format!("humbled-ble-pub-{}", std::process::id()));
    std::fs::create_dir_all(&tmp_dir).unwrap();
    let pub_path = tmp_dir.join("humbled.pub");
    std::fs::write(
        &pub_path,
        format!("ssh-ed25519 {} pure-ble@esp32\n", BASE64.encode(&wire_pk)),
    )
    .unwrap();

    // Closed TCP port ensures zero local signer connectivity
    let probe = TcpListener::bind("127.0.0.1:0").unwrap();
    let dead_port = probe.local_addr().unwrap().port();
    drop(probe);

    let registry = PendingSignRegistry::new();
    let backend = HostedBackend::with_v11_options(
        &format!("127.0.0.1:{dead_port}"),
        "http://127.0.0.1:9999",
        true,
        registry.clone(),
        DEFAULT_APP_ORIGIN,
        10,
        true,
    )
    .with_fallback_pubkey_path(&pub_path)
    .with_browser_launch_disabled(true);

    let ids = backend
        .get_identities()
        .expect("pure --ble fallback loads .pub");
    assert_eq!(ids.len(), 1);
    assert_eq!(ids[0].0, wire_pk);
    assert_eq!(ids[0].1, "pure-ble@esp32");

    let sig_for_thread = expected_sig.clone();
    let reg_for_thread = registry.clone();
    let submitter = std::thread::spawn(move || {
        // Wait until HostedBackend::sign registers a pending entry, then deliver signature via paste
        for _ in 0..200 {
            if let Ok(active) = std::fs::read_to_string(".ai/humbled_active_session.json") {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(&active) {
                    if v.get("status").and_then(|s| s.as_str()) == Some("pending") {
                        if let Some(req_id) = v.get("correlation_id").and_then(|s| s.as_str()) {
                            // Verify tok= was scrubbed from workspace session file (HMB-2026-018)
                            let auth_url = v.get("auth_url").and_then(|s| s.as_str()).unwrap_or("");
                            assert!(
                                !auth_url.contains("tok="),
                                "tok= leaked into active_session.json: {auth_url}"
                            );
                            let paste = encode_paste_string(req_id, &sig_for_thread);
                            if reg_for_thread.submit_paste(&paste).is_ok() {
                                return true;
                            }
                        }
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        false
    });

    let signed = backend
        .sign(&wire_pk, data, 0)
        .expect("pure --ble sign succeeds via registry without local TCP signer");
    assert_eq!(signed, expected_sig);
    assert!(submitter.join().unwrap());

    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn test_v11_cancel_with_token() {
    let (_sk, wire_pk) = make_test_keypair(0x55);
    let registry = PendingSignRegistry::new();
    let token = registry
        .begin_with_1p(
            "req-cancel-1".into(),
            "SHA256:cancel-test".into(),
            wire_pk,
            b"cancel-payload".to_vec(),
            Duration::from_secs(30),
            Some("sid-upstream-42".into()),
            false,
        )
        .expect("begin pending with session id");

    assert_eq!(
        registry.cancel_with_token("req-cancel-1", "wrong-token"),
        Err(SubmitError::TokenInvalidOrReused)
    );
    assert_eq!(
        registry.cancel_with_token("wrong-req", &token),
        Err(SubmitError::RequestMismatch)
    );
    assert!(
        registry.peek_pending_details("req-cancel-1").is_some(),
        "failed cancel must keep pending slot intact"
    );

    let canceled_sid = registry
        .cancel_with_token("req-cancel-1", &token)
        .expect("valid cancel succeeds");
    assert_eq!(canceled_sid.as_deref(), Some("sid-upstream-42"));
    assert!(
        registry.peek_pending_details("req-cancel-1").is_none(),
        "pending slot cleared after valid cancel"
    );
}
