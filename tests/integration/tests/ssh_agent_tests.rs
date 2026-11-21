use std::io::{Cursor, Read};
use std::net::TcpListener;
use std::sync::Arc;
use std::thread;

use humbled_agent::*;
use humbled_protocol::*;
use humbled_signer::SignerService;
use humbled_test_support::verify_ssh_wire_signature;

fn spawn_test_signer(addr: &str) -> Arc<SignerService> {
    let signer = Arc::new(SignerService::with_ephemeral_identity("test-signer@xous"));
    signer.set_require_authorization(false);
    let listener = TcpListener::bind(addr).expect("Bind test signer");
    let signer_clone = Arc::clone(&signer);

    thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let s = Arc::clone(&signer_clone);
            thread::spawn(move || {
                while let Ok(req) = Request::read_from(&mut stream) {
                    let resp = s.dispatch(&req);
                    if resp.write_to(&mut stream).is_err() {
                        break;
                    }
                }
            });
        }
    });

    signer
}

#[test]
fn test_agent_with_hosted_signer_backend() {
    let signer_addr = "127.0.0.1:44655";
    let _signer = spawn_test_signer(signer_addr);
    thread::sleep(std::time::Duration::from_millis(100));

    let backend = HostedBackend::with_options(signer_addr, "http://127.0.0.1:44556", false);

    // 1. Request Identities
    let req_identities = vec![SSH_AGENTC_REQUEST_IDENTITIES];
    let resp = process_agent_request(&backend, &req_identities);
    assert_eq!(resp[0], SSH_AGENT_IDENTITIES_ANSWER);

    let mut cursor = Cursor::new(&resp[1..]);
    let mut count_bytes = [0u8; 4];
    cursor.read_exact(&mut count_bytes).unwrap();
    let count = u32::from_be_bytes(count_bytes);
    assert_eq!(count, 1);

    let pubkey_blob = read_ssh_string(&mut cursor).unwrap();
    let comment = read_ssh_string(&mut cursor).unwrap();
    assert_eq!(String::from_utf8_lossy(&comment), "test-signer@xous");

    // 2. Request Sign
    let challenge = b"TEST_AGENT_SIGNING_CHALLENGE_PAYLOAD";
    let mut req_sign = vec![SSH_AGENTC_SIGN_REQUEST];
    write_ssh_string(&mut req_sign, &pubkey_blob).unwrap();
    write_ssh_string(&mut req_sign, challenge).unwrap();
    req_sign.extend_from_slice(&0u32.to_be_bytes()); // flags = 0

    let sign_resp = process_agent_request(&backend, &req_sign);
    assert_eq!(sign_resp[0], SSH_AGENT_SIGN_RESPONSE);

    let mut sig_cursor = Cursor::new(&sign_resp[1..]);
    let sig_blob = read_ssh_string(&mut sig_cursor).unwrap();

    let raw_pubkey = &pubkey_blob[19..51];
    let valid = verify_ssh_wire_signature(raw_pubkey, challenge, &sig_blob);
    assert!(
        valid,
        "Signature generated via hosted backend must be verifiable"
    );
}

#[test]
fn test_agent_failure_when_signer_is_down() {
    // Unreachable loopback port where no service is listening
    let unreachable_addr = "127.0.0.1:44699";
    let backend = HostedBackend::new(unreachable_addr);

    // 1. Request identities returns failure
    let req_identities = vec![SSH_AGENTC_REQUEST_IDENTITIES];
    let resp = process_agent_request(&backend, &req_identities);
    assert_eq!(resp, vec![SSH_AGENT_FAILURE]);

    // 2. Sign request returns failure
    let mut req_sign = vec![SSH_AGENTC_SIGN_REQUEST];
    write_ssh_string(&mut req_sign, b"dummy-key").unwrap();
    write_ssh_string(&mut req_sign, b"dummy-data").unwrap();
    req_sign.extend_from_slice(&0u32.to_be_bytes());

    let resp_sign = process_agent_request(&backend, &req_sign);
    assert_eq!(resp_sign, vec![SSH_AGENT_FAILURE]);
}

#[test]
fn test_agent_failure_on_wrong_key() {
    let mock_backend = MockBackend::new("mock@humbled");

    let wrong_key = b"\0\0\0\x0bssh-ed25519\0\0\0\x20WRONG_PUBLIC_KEY_BYTES_32BYTES!";
    let mut req_sign = vec![SSH_AGENTC_SIGN_REQUEST];
    write_ssh_string(&mut req_sign, wrong_key).unwrap();
    write_ssh_string(&mut req_sign, b"challenge-data").unwrap();
    req_sign.extend_from_slice(&0u32.to_be_bytes());

    let resp = process_agent_request(&mock_backend, &req_sign);
    assert_eq!(
        resp,
        vec![SSH_AGENT_FAILURE],
        "Signing request for unknown key must return SSH_AGENT_FAILURE"
    );
}
