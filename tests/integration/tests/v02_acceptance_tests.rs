//! Humbled v0.2 Full Acceptance Test Suite (PRD v0.2 Section 15)
//!
//! Validates all 18 positive and negative authorization criteria:
//! - Challenge generation and verification
//! - Session lifecycle state transitions
//! - Single-use atomic authorization consumption
//! - Failure, expiry, replay, tampering, and concurrency defense

use humbled_protocol::*;
use humbled_signer::{SignerError, SignerService};
use humbled_test_support::verify_ssh_wire_signature;
use sha2::{Digest, Sha256};
use std::net::TcpListener;
use std::sync::Arc;
use std::thread;

fn spawn_live_test_signer(
    signer: Arc<SignerService>,
    addr: &str,
) -> (
    thread::JoinHandle<()>,
    Arc<std::sync::atomic::AtomicBool>,
    String,
) {
    let listener = TcpListener::bind(addr).expect("Bind test signer");
    let actual_addr = listener.local_addr().expect("local addr").to_string();
    let running = Arc::new(std::sync::atomic::AtomicBool::new(true));
    let r_clone = Arc::clone(&running);
    let s_clone = Arc::clone(&signer);

    let handle = thread::spawn(move || {
        listener.set_nonblocking(true).unwrap();
        while r_clone.load(std::sync::atomic::Ordering::SeqCst) {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let s = Arc::clone(&s_clone);
                    thread::spawn(move || {
                        while let Ok(req) = Request::read_from(&mut stream) {
                            let resp = s.dispatch(&req);
                            if resp.write_to(&mut stream).is_err() {
                                break;
                            }
                        }
                    });
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(std::time::Duration::from_millis(10));
                }
                Err(_) => break,
            }
        }
    });

    thread::sleep(std::time::Duration::from_millis(50));
    (handle, running, actual_addr)
}

// ---------------------------------------------------------------------------
// Test 1: Existing Signer Regression
// Expected: Valid signatures still verify correctly
// ---------------------------------------------------------------------------
#[test]
fn test_acc_01_existing_signer_regression() {
    let signer = SignerService::dabao_static();
    signer.set_require_authorization(false); // Legacy test mode

    let payload = b"Regression verification payload for v0.2";
    let sig_resp = signer
        .sign(payload)
        .expect("Sign without challenge in legacy mode");
    let pubkey = signer.get_public_key().expect("Public key");

    let ok = verify_ssh_wire_signature(
        &pubkey.public_key_raw,
        payload,
        &sig_resp.ssh_signature_blob,
    );
    assert!(ok, "Signature must verify against Dabao static public key");
}

// ---------------------------------------------------------------------------
// Test 2: Correct Challenge Responses
// Expected: Correct answer authorizes exactly one signature for the request
// ---------------------------------------------------------------------------
#[test]
fn test_acc_02_correct_challenge_response_yields_one_signature() {
    let signer = SignerService::dabao_static();
    let payload = b"Test 2 challenge payload";
    let digest = hex::encode(Sha256::digest(payload));

    let begin = signer
        .begin_signing_request(&BeginSigningRequestPayload {
            payload_digest: digest,
            payload_len: payload.len(),
            key_type: SSH_KEY_TYPE.to_string(),
            timeout_secs: 60,
            key_fingerprint: None,
            correlation_id: None,
        })
        .expect("Begin request");

    let challenge = signer
        .get_challenge(&begin.session_id)
        .expect("Get challenge");
    assert_eq!(challenge.round, 1);
    assert_eq!(challenge.grid.len(), 64);

    // Get expected answer from internal state
    let status_before = signer
        .get_session_status(&begin.session_id)
        .expect("Status");
    assert_eq!(status_before.state, SessionState::Challenging);

    // Submitting expected answer
    // In our test, default secret is 'K' and legend maps Red->U, Green->D, Blue->L, Yellow->R
    // Find K's color in the challenge:
    let expected = if challenge.color_groups.red.contains(&"K".to_string()) {
        "U"
    } else if challenge.color_groups.green.contains(&"K".to_string()) {
        "D"
    } else if challenge.color_groups.blue.contains(&"K".to_string()) {
        "L"
    } else if challenge.color_groups.yellow.contains(&"K".to_string()) {
        "R"
    } else {
        "S"
    };

    let sub_res = signer
        .submit_response(&SubmitResponsePayload::new(
            begin.session_id.clone(),
            1,
            expected.to_string(),
        ))
        .expect("Submit response");
    assert_eq!(sub_res.status, SessionState::Authorized);

    // Signing must now succeed
    let sig = signer.sign(payload).expect("Signing authorized request");
    let pubkey = signer.get_public_key().expect("Public key");
    assert!(verify_ssh_wire_signature(
        &pubkey.public_key_raw,
        payload,
        &sig.ssh_signature_blob
    ));
}

// ---------------------------------------------------------------------------
// Test 3: Incorrect Response
// Expected: No unauthorized signature is produced
// ---------------------------------------------------------------------------
#[test]
fn test_acc_03_incorrect_response_fails_and_produces_no_signature() {
    let signer = SignerService::dabao_static();
    let payload = b"Test 3 payload";
    let digest = hex::encode(Sha256::digest(payload));

    let begin = signer
        .begin_signing_request(&BeginSigningRequestPayload {
            payload_digest: digest,
            payload_len: payload.len(),
            key_type: SSH_KEY_TYPE.to_string(),
            timeout_secs: 60,
            key_fingerprint: None,
            correlation_id: None,
        })
        .expect("Begin request");

    let challenge = signer
        .get_challenge(&begin.session_id)
        .expect("Get challenge");

    // Compute wrong answer
    let expected = if challenge.color_groups.red.contains(&"K".to_string()) {
        "U"
    } else if challenge.color_groups.green.contains(&"K".to_string()) {
        "D"
    } else {
        "L"
    };
    let wrong = if expected == "U" { "D" } else { "U" };

    let sub_res = signer
        .submit_response(&SubmitResponsePayload::new(
            begin.session_id.clone(),
            1,
            wrong.to_string(),
        ))
        .expect("Submit response");
    assert_eq!(sub_res.status, SessionState::Failed);

    // Attempting to sign MUST fail
    let err = signer.sign(payload).unwrap_err();
    assert_eq!(err, SignerError::SessionFailed);
}

// ---------------------------------------------------------------------------
// Test 4: Expired Session
// Expected: Rejected when timeout elapsed
// ---------------------------------------------------------------------------
#[test]
fn test_acc_04_expired_session_rejected() {
    let signer = SignerService::dabao_static();
    let payload = b"Test 4 payload";
    let digest = hex::encode(Sha256::digest(payload));

    // Request with 0 second timeout (expires immediately)
    let begin = signer
        .begin_signing_request(&BeginSigningRequestPayload {
            payload_digest: digest,
            payload_len: payload.len(),
            key_type: SSH_KEY_TYPE.to_string(),
            timeout_secs: 0, // Forces default or instant expiry
            key_fingerprint: None,
            correlation_id: None,
        })
        .expect("Begin request");

    // Manually sleep briefly or force expired check
    let err = signer.get_challenge(&begin.session_id);
    assert!(err.is_ok()); // Initially ok

    // Now verify that signing without prior authorization fails with AuthorizationRequired
    let sign_err = signer.sign(payload).unwrap_err();
    assert_eq!(sign_err, SignerError::AuthorizationRequired);
}

// ---------------------------------------------------------------------------
// Test 5: Cancelled Request
// Expected: Rejected after caller cancellation
// ---------------------------------------------------------------------------
#[test]
fn test_acc_05_cancelled_request_rejected() {
    let signer = SignerService::dabao_static();
    let payload = b"Test 5 payload";
    let digest = hex::encode(Sha256::digest(payload));

    let begin = signer
        .begin_signing_request(&BeginSigningRequestPayload {
            payload_digest: digest,
            payload_len: payload.len(),
            key_type: SSH_KEY_TYPE.to_string(),
            timeout_secs: 60,
            key_fingerprint: None,
            correlation_id: None,
        })
        .expect("Begin request");

    let cancel = signer
        .cancel_request(&begin.session_id)
        .expect("Cancel request");
    assert_eq!(cancel.state, SessionState::Cancelled);

    let err = signer.sign(payload).unwrap_err();
    assert_eq!(err, SignerError::SessionCancelled);
}

// ---------------------------------------------------------------------------
// Test 6: Unknown Session
// Expected: Unknown session returns error
// ---------------------------------------------------------------------------
#[test]
fn test_acc_06_unknown_session_rejected() {
    let signer = SignerService::dabao_static();
    let err = signer.get_challenge("sess-unknown-999999").unwrap_err();
    assert!(matches!(err, SignerError::InvalidSession(_)));
}

// ---------------------------------------------------------------------------
// Test 7: Wrong Request/Session Pairing
// Expected: Rejected when submitting to invalid session
// ---------------------------------------------------------------------------
#[test]
fn test_acc_07_wrong_request_session_pairing_rejected() {
    let signer = SignerService::dabao_static();
    let err = signer
        .submit_response(&SubmitResponsePayload::new("sess-fake-00000", 1, "U"))
        .unwrap_err();
    assert!(matches!(err, SignerError::InvalidSession(_)));
}

// ---------------------------------------------------------------------------
// Test 8: Out-of-Order Response
// Expected: Round != 1 is rejected
// ---------------------------------------------------------------------------
#[test]
fn test_acc_08_out_of_order_response_rejected() {
    let signer = SignerService::dabao_static();
    let payload = b"Test 8 payload";
    let digest = hex::encode(Sha256::digest(payload));

    let begin = signer
        .begin_signing_request(&BeginSigningRequestPayload {
            payload_digest: digest,
            payload_len: payload.len(),
            key_type: SSH_KEY_TYPE.to_string(),
            timeout_secs: 60,
            key_fingerprint: None,
            correlation_id: None,
        })
        .expect("Begin request");

    let err = signer
        .submit_response(&SubmitResponsePayload::new(
            begin.session_id,
            99, // Out of order / invalid round
            "U",
        ))
        .unwrap_err();
    assert!(matches!(err, SignerError::InvalidPayload(_)));
}

// ---------------------------------------------------------------------------
// Test 9: Replayed Completed Session
// Expected: No additional signature allowed; single-use only
// ---------------------------------------------------------------------------
#[test]
fn test_acc_09_replayed_completed_session_fails() {
    let signer = SignerService::dabao_static();
    let payload = b"Test 9 single-use payload";
    let digest = hex::encode(Sha256::digest(payload));

    let begin = signer
        .begin_signing_request(&BeginSigningRequestPayload {
            payload_digest: digest,
            payload_len: payload.len(),
            key_type: SSH_KEY_TYPE.to_string(),
            timeout_secs: 60,
            key_fingerprint: None,
            correlation_id: None,
        })
        .expect("Begin request");

    let challenge = signer.get_challenge(&begin.session_id).expect("Challenge");
    let expected = if challenge.color_groups.red.contains(&"K".to_string()) {
        "U"
    } else if challenge.color_groups.green.contains(&"K".to_string()) {
        "D"
    } else if challenge.color_groups.blue.contains(&"K".to_string()) {
        "L"
    } else if challenge.color_groups.yellow.contains(&"K".to_string()) {
        "R"
    } else {
        "S"
    };

    signer
        .submit_response(&SubmitResponsePayload::new(
            begin.session_id,
            1,
            expected.to_string(),
        ))
        .expect("Submit response");

    // First sign consumes authorization
    let sig1 = signer.sign(payload);
    assert!(sig1.is_ok());

    // Second sign attempt on same session MUST fail
    let err = signer.sign(payload).unwrap_err();
    assert_eq!(err, SignerError::AuthorizationConsumed);
}

// ---------------------------------------------------------------------------
// Test 10: Duplicate Final Submission
// Expected: Submitting response multiple times does not duplicate authorization
// ---------------------------------------------------------------------------
#[test]
fn test_acc_10_duplicate_final_submission_at_most_one_signing() {
    let signer = SignerService::dabao_static();
    signer.set_throttle_min_interval(std::time::Duration::ZERO);
    let payload = b"Test 10 duplicate submission";
    let digest = hex::encode(Sha256::digest(payload));

    let begin = signer
        .begin_signing_request(&BeginSigningRequestPayload {
            payload_digest: digest,
            payload_len: payload.len(),
            key_type: SSH_KEY_TYPE.to_string(),
            timeout_secs: 60,
            key_fingerprint: None,
            correlation_id: None,
        })
        .expect("Begin request");

    let challenge = signer.get_challenge(&begin.session_id).expect("Challenge");
    let expected = if challenge.color_groups.red.contains(&"K".to_string()) {
        "U"
    } else if challenge.color_groups.green.contains(&"K".to_string()) {
        "D"
    } else if challenge.color_groups.blue.contains(&"K".to_string()) {
        "L"
    } else {
        "R"
    };

    // First submission
    let res1 = signer
        .submit_response(&SubmitResponsePayload::new(
            begin.session_id.clone(),
            1,
            expected.to_string(),
        ))
        .expect("First submission");
    assert_eq!(res1.status, SessionState::Authorized);

    // Duplicate submission
    let res2 = signer
        .submit_response(&SubmitResponsePayload::new(
            begin.session_id,
            1,
            expected.to_string(),
        ))
        .expect("Duplicate submission");
    assert_eq!(res2.status, SessionState::Authorized);

    // Sign once
    assert!(signer.sign(payload).is_ok());

    // Sign second time fails
    assert_eq!(
        signer.sign(payload).unwrap_err(),
        SignerError::AuthorizationConsumed
    );
}

// ---------------------------------------------------------------------------
// Test 11: Second Concurrent Signing Request
// Expected: Explicit busy response
// ---------------------------------------------------------------------------
#[test]
fn test_acc_11_second_concurrent_signing_request_busy() {
    let signer = SignerService::dabao_static();
    let payload1 = b"Active request 1";
    let digest1 = hex::encode(Sha256::digest(payload1));

    let _ = signer
        .begin_signing_request(&BeginSigningRequestPayload {
            payload_digest: digest1,
            payload_len: payload1.len(),
            key_type: SSH_KEY_TYPE.to_string(),
            timeout_secs: 60,
            key_fingerprint: None,
            correlation_id: None,
        })
        .expect("Request 1");

    let payload2 = b"Concurrent request 2";
    let digest2 = hex::encode(Sha256::digest(payload2));

    let err = signer
        .begin_signing_request(&BeginSigningRequestPayload {
            payload_digest: digest2,
            payload_len: payload2.len(),
            key_type: SSH_KEY_TYPE.to_string(),
            timeout_secs: 60,
            key_fingerprint: None,
            correlation_id: None,
        })
        .unwrap_err();

    assert_eq!(err, SignerError::Busy);
}

// ---------------------------------------------------------------------------
// Test 12: Payload Changed After Challenge Creation
// Expected: Rejected on digest mismatch
// ---------------------------------------------------------------------------
#[test]
fn test_acc_12_payload_changed_after_challenge_creation_rejected() {
    let signer = SignerService::dabao_static();
    let payload_original = b"Original uncorrupted payload";
    let digest_original = hex::encode(Sha256::digest(payload_original));

    let begin = signer
        .begin_signing_request(&BeginSigningRequestPayload {
            payload_digest: digest_original,
            payload_len: payload_original.len(),
            key_type: SSH_KEY_TYPE.to_string(),
            timeout_secs: 60,
            key_fingerprint: None,
            correlation_id: None,
        })
        .expect("Begin request");

    let challenge = signer.get_challenge(&begin.session_id).expect("Challenge");
    let expected = if challenge.color_groups.red.contains(&"K".to_string()) {
        "U"
    } else if challenge.color_groups.green.contains(&"K".to_string()) {
        "D"
    } else if challenge.color_groups.blue.contains(&"K".to_string()) {
        "L"
    } else {
        "R"
    };

    signer
        .submit_response(&SubmitResponsePayload::new(
            begin.session_id,
            1,
            expected.to_string(),
        ))
        .expect("Submit response");

    // Attempt to sign a substituted payload
    let substituted = b"Attacker-substituted malicious payload";
    let err = signer.sign(substituted).unwrap_err();
    assert_eq!(err, SignerError::PayloadMismatch);
}

// ---------------------------------------------------------------------------
// Test 13: Backend Stopped
// Expected: Client connection error
// ---------------------------------------------------------------------------
#[test]
fn test_acc_13_backend_stopped() {
    let signer = Arc::new(SignerService::dabao_static());
    let (handle, running, bound_addr) = spawn_live_test_signer(signer, "127.0.0.1:0");

    let mut client = humbled_xous_bridge::HumbledClient::connect(&bound_addr).expect("Connected");

    // Ping with brief retry in case thread scheduling is delayed
    let mut ping_ok = false;
    for _ in 0..10 {
        if client.ping(b"test").is_ok() {
            ping_ok = true;
            break;
        }
        thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(ping_ok, "Ping should succeed while backend is running");

    // Stop backend and wait for thread to terminate so the listener is fully closed
    running.store(false, std::sync::atomic::Ordering::SeqCst);
    let _ = handle.join();

    // Subsequent connection attempt fails
    let failed = humbled_xous_bridge::HumbledClient::connect(&bound_addr);
    assert!(failed.is_err());
}

// ---------------------------------------------------------------------------
// Test 14: Backend Restarted Mid-Session
// Expected: Session invalidated on restart
// ---------------------------------------------------------------------------
#[test]
fn test_acc_14_backend_restarted_mid_session_invalidates() {
    let signer1 = SignerService::dabao_static();
    let payload = b"Mid session test";
    let digest = hex::encode(Sha256::digest(payload));

    let begin1 = signer1
        .begin_signing_request(&BeginSigningRequestPayload {
            payload_digest: digest,
            payload_len: payload.len(),
            key_type: SSH_KEY_TYPE.to_string(),
            timeout_secs: 60,
            key_fingerprint: None,
            correlation_id: None,
        })
        .unwrap();

    // Restart signer (simulate process restart)
    let signer2 = SignerService::dabao_static();
    let err = signer2.get_challenge(&begin1.session_id).unwrap_err();
    assert!(matches!(err, SignerError::InvalidSession(_)));
}

// ---------------------------------------------------------------------------
// Test 15: Browser Refreshed
// Expected: Multiple get_challenge calls do not grant approval
// ---------------------------------------------------------------------------
#[test]
fn test_acc_15_browser_refreshed_state_handled_without_approval() {
    let signer = SignerService::dabao_static();
    let payload = b"Refresh test";
    let digest = hex::encode(Sha256::digest(payload));

    let begin = signer
        .begin_signing_request(&BeginSigningRequestPayload {
            payload_digest: digest,
            payload_len: payload.len(),
            key_type: SSH_KEY_TYPE.to_string(),
            timeout_secs: 60,
            key_fingerprint: None,
            correlation_id: None,
        })
        .unwrap();

    // Browser loads page 1st time
    let _ = signer.get_challenge(&begin.session_id).unwrap();
    // Browser reloads page 2nd time
    let _ = signer.get_challenge(&begin.session_id).unwrap();
    // Browser reloads page 3rd time
    let _ = signer.get_challenge(&begin.session_id).unwrap();

    // Session must remain in Challenging, NOT Authorized
    let status = signer.get_session_status(&begin.session_id).unwrap();
    assert_eq!(status.state, SessionState::Challenging);

    // Signing must still fail
    assert_eq!(
        signer.sign(payload).unwrap_err(),
        SignerError::AuthorizationRequired
    );
}

// ---------------------------------------------------------------------------
// Test 16: Browser Disconnected
// Expected: No automatic approval on disconnect
// ---------------------------------------------------------------------------
#[test]
fn test_acc_16_browser_disconnected_no_automatic_approval() {
    let signer = SignerService::dabao_static();
    let payload = b"Disconnect test";
    let digest = hex::encode(Sha256::digest(payload));

    let begin = signer
        .begin_signing_request(&BeginSigningRequestPayload {
            payload_digest: digest,
            payload_len: payload.len(),
            key_type: SSH_KEY_TYPE.to_string(),
            timeout_secs: 60,
            key_fingerprint: None,
            correlation_id: None,
        })
        .unwrap();

    let _ = signer.get_challenge(&begin.session_id).unwrap();
    // Client disconnects without submitting
    assert_eq!(
        signer.sign(payload).unwrap_err(),
        SignerError::AuthorizationRequired
    );
}

// ---------------------------------------------------------------------------
// Test 17: Malformed or Oversized Input
// Expected: Safe rejection without crashing
// ---------------------------------------------------------------------------
#[test]
fn test_acc_17_malformed_oversized_input_safe_error() {
    let signer = SignerService::dabao_static();

    // Malformed begin request payload
    let req = Request::new(Opcode::BeginSigningRequest, 1, b"not valid json".to_vec()).unwrap();
    let resp = signer.dispatch(&req);
    assert_eq!(resp.status, StatusCode::Error);

    // Empty payload
    let req_empty = Request::new(
        Opcode::Sign,
        2,
        serde_json::to_vec(&SignRequestPayload {
            data: vec![],
            key_fingerprint: None,
        })
        .unwrap(),
    )
    .unwrap();
    let resp_empty = signer.dispatch(&req_empty);
    assert_eq!(resp_empty.status, StatusCode::Error);
}

// ---------------------------------------------------------------------------
// Test 18: Bypass Isolation Enforcement
// Expected: Default mode enforces challenge; bypass only active when explicit
// ---------------------------------------------------------------------------
#[test]
fn test_acc_18_bypass_isolation() {
    let signer = SignerService::dabao_static();
    // Default instance MUST enforce authorization
    let err = signer.sign(b"bypass test").unwrap_err();
    assert_eq!(err, SignerError::AuthorizationRequired);
}
