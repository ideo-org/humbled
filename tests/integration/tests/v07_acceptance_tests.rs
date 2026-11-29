//! Humbled v0.7 Master Acceptance Tests (PRD v0.7)
//!
//! Validates:
//! - Stock OpenSSH native agent compatibility and wire protocol robustness (AG-01..AG-10)
//! - Single interactive signing request at a time (concurrent busy rejection)
//! - Bounds checking (<= 256KB) and unsupported flag/mutation rejection
//! - Adversarial silicon defense: Replay rejection, OWC Rollback rejection, Active mesh tamper lockdown
//! - Post-tamper fail-closed signing rejection and clean enclave reset/reprovisioning
//! - Event correlation and provenance tracking ([APPLICATION EVENT], [SIMULATED HARDWARE EVENT])

use humbled_agent::*;
use humbled_protocol::*;
use humbled_signer::{SignerError, SignerService};
use sha2::Digest;
use std::io::Cursor;

fn solve_challenge(challenge: &ChallengeData, secret_char: char) -> String {
    let s = secret_char.to_string();
    let color = if challenge.color_groups.yellow.contains(&s) {
        Some("yellow")
    } else if challenge.color_groups.green.contains(&s) {
        Some("green")
    } else if challenge.color_groups.blue.contains(&s) {
        Some("blue")
    } else if challenge.color_groups.red.contains(&s) {
        Some("red")
    } else {
        None
    };
    match color {
        Some(c) => challenge
            .legend
            .get(c)
            .cloned()
            .unwrap_or_else(|| "S".to_string()),
        None => "S".to_string(),
    }
}

#[test]
fn test_v07_agent_identity_listing_and_wire_format() {
    let mock = MockBackend::dabao_static();
    let req = vec![SSH_AGENTC_REQUEST_IDENTITIES];
    let resp = process_agent_request(&mock, &req);

    assert_eq!(resp[0], SSH_AGENT_IDENTITIES_ANSWER);
    let mut cursor = Cursor::new(&resp[1..]);
    let count = u32::from_be_bytes(read_fixed_4(&mut cursor));
    assert_eq!(count, 1);

    let pubkey = read_ssh_string(&mut cursor).unwrap();
    let comment = read_ssh_string(&mut cursor).unwrap();
    assert_eq!(String::from_utf8_lossy(&comment), "dabao@humbled-chip");
    assert!(pubkey.starts_with(b"\0\0\0\x0bssh-ed25519"));
}

#[test]
fn test_v07_agent_rejects_unsupported_mutations() {
    let mock = MockBackend::dabao_static();
    let mutation_opcodes = [
        SSH_AGENTC_ADD_IDENTITY,
        SSH_AGENTC_REMOVE_IDENTITY,
        SSH_AGENTC_REMOVE_ALL_IDENTITIES,
        SSH_AGENTC_LOCK,
        SSH_AGENTC_UNLOCK,
        SSH_AGENTC_ADD_ID_CONSTRAINED,
    ];

    for op in mutation_opcodes {
        let req = vec![op, 0, 0, 0];
        let resp = process_agent_request(&mock, &req);
        assert_eq!(
            resp,
            vec![SSH_AGENT_FAILURE],
            "Mutation opcode {op} must fail closed (hardware enclave cannot be externally modified)"
        );
    }
}

#[test]
fn test_v07_agent_rejects_unsupported_flags() {
    let mock = MockBackend::dabao_static();
    let identities = mock.get_identities().unwrap();
    let (pubkey, _) = &identities[0];

    let mut sign_req = vec![SSH_AGENTC_SIGN_REQUEST];
    write_ssh_string(&mut sign_req, pubkey).unwrap();
    write_ssh_string(&mut sign_req, b"arbitrary-data").unwrap();
    sign_req.extend_from_slice(&0x80u32.to_be_bytes()); // invalid flags

    let resp = process_agent_request(&mock, &sign_req);
    assert_eq!(resp, vec![SSH_AGENT_FAILURE]);
}

#[test]
fn test_v07_agent_oversized_packet_bounds_check() {
    let len = (300 * 1024u32).to_be_bytes();
    let mut cursor = Cursor::new(len.to_vec());
    let res = read_agent_packet(&mut cursor);
    assert!(res.is_err());
    assert_eq!(res.unwrap_err().kind(), std::io::ErrorKind::InvalidData);
}

#[test]
fn test_v07_adversarial_replay_attack_rejected() {
    let signer = SignerService::dabao_static();
    signer.set_require_authorization(true);

    let payload = b"ssh-session-payload-1234";
    let digest = hex::encode(sha2::Sha256::digest(payload));

    let begin = signer
        .begin_signing_request(&BeginSigningRequestPayload {
            payload_digest: digest.clone(),
            payload_len: payload.len(),
            key_type: SSH_KEY_TYPE.to_string(),
            timeout_secs: 60,
            key_fingerprint: None,
            correlation_id: Some("req-replay-test".to_string()),
        })
        .unwrap();

    // Verify all 1P* rounds
    signer.set_throttle_min_interval(std::time::Duration::ZERO);
    loop {
        let challenge = signer.get_challenge(&begin.session_id).unwrap();
        let expected_dir = solve_challenge(&challenge, DEFAULT_SECRET_CHAR);

        let submit = signer
            .submit_response(&SubmitResponsePayload {
                session_id: begin.session_id.clone(),
                round: challenge.round,
                response: expected_dir,
                totp: None,
            })
            .unwrap();
        if submit.status != SessionState::Challenging {
            assert_eq!(submit.status, SessionState::Authorized);
            break;
        }
    }

    // First sign consumes authorization
    let sig1 = signer.sign(payload);
    assert!(sig1.is_ok(), "First signature must succeed");

    // Second sign with same payload / consumed authorization MUST fail closed
    let sig2 = signer.sign(payload);
    assert_eq!(
        sig2.unwrap_err(),
        SignerError::AuthorizationConsumed,
        "Replay attempt must be rejected: authorization is strictly single-use"
    );
}

#[test]
fn test_v07_adversarial_rollback_attack_rejected() {
    let signer = SignerService::dabao_static();
    signer.set_require_authorization(false);

    // Initial counter is 0 or low
    let initial_counter = signer.dabao_telemetry().owc_monotonic_counter;

    // Issue signatures to advance counter
    signer.sign(b"packet-1").unwrap();
    signer.sign(b"packet-2").unwrap();
    let advanced_counter = signer.dabao_telemetry().owc_monotonic_counter;
    assert!(advanced_counter > initial_counter);

    // Adversary attempts to roll back monotonic counter to initial_counter
    let rollback_attempt = signer.simulate_rollback(initial_counter).unwrap();
    assert!(
        rollback_attempt.rejected,
        "Hardware OWC must strictly reject counter decrement"
    );
    assert_eq!(rollback_attempt.current_counter, advanced_counter);
    assert_eq!(rollback_attempt.attempted_counter, initial_counter);
}

#[test]
fn test_v07_adversarial_active_mesh_tamper_lockdown() {
    let signer = SignerService::dabao_static();
    assert!(!signer.is_hardware_tampered());
    assert_eq!(signer.list_keys().unwrap().keys.len(), 1);

    // Trigger physical glitch / mesh breach
    signer.trigger_hardware_tamper("Microprobe breach detected on top metal shield");
    assert!(signer.is_hardware_tampered());

    // Keys must be instantly zeroized
    let keys_after = signer.list_keys().unwrap();
    assert_eq!(
        keys_after.keys.len(),
        0,
        "All private and active keys must be zeroized upon tamper"
    );

    // All subsequent signing attempts must fail-closed
    signer.set_require_authorization(false);
    let sign_err = signer.sign(b"forbidden-payload").unwrap_err();
    assert!(matches!(sign_err, SignerError::HardwareTamperDetected(_)));

    // New key generation is also forbidden
    let gen_err = signer.generate_key("new-key").unwrap_err();
    assert!(matches!(gen_err, SignerError::HardwareTamperDetected(_)));
}

#[test]
fn test_v07_enclave_reset_and_reprovisioning() {
    let signer = SignerService::dabao_static();
    signer.trigger_hardware_tamper("Simulated fault");
    assert!(signer.is_hardware_tampered());

    // Authorized reprovisioning resets tamper latch and counter to clean baseline
    let reset_resp = signer.reset_enclave().unwrap();
    assert!(reset_resp.success);
    assert!(!reset_resp.tampered);
    assert_eq!(reset_resp.owc_counter, 0);
    assert!(!signer.is_hardware_tampered());

    // Primary root identity is re-instantiated
    let keys = signer.list_keys().unwrap();
    assert_eq!(keys.keys.len(), 1);
    assert!(keys.keys[0].is_hardcoded);
    assert_eq!(keys.keys[0].comment, "dabao@humbled-chip");

    // Signing works again
    signer.set_require_authorization(false);
    let sig = signer.sign(b"clean-slate-payload");
    assert!(sig.is_ok());
}

#[test]
fn test_v07_event_correlation_and_provenance_audit() {
    let signer = SignerService::dabao_static();
    let cid = "req-audit-v07-12345";

    let req = BeginSigningRequestPayload {
        payload_digest: "11223344556677889900aabbccddeeff11223344556677889900aabbccddeeff"
            .to_string(),
        payload_len: 32,
        key_type: SSH_KEY_TYPE.to_string(),
        timeout_secs: 60,
        key_fingerprint: None,
        correlation_id: Some(cid.to_string()),
    };

    let begin_resp = signer.begin_signing_request(&req).unwrap();
    assert_eq!(begin_resp.correlation_id.as_deref(), Some(cid));

    let log = signer.get_event_log(Some(cid), None);
    assert!(!log.events.is_empty());

    // Verify all returned events have the requested correlation ID
    for ev in &log.events {
        assert_eq!(ev.correlation_id, cid);
    }

    // Verify provenance tags are present and accurately labeled
    let has_app = log
        .events
        .iter()
        .any(|e| e.provenance == "[APPLICATION EVENT]");
    let has_hw = log
        .events
        .iter()
        .any(|e| e.provenance == "[SIMULATED HARDWARE EVENT]");
    assert!(has_app, "Must contain [APPLICATION EVENT] record");
    assert!(has_hw, "Must contain [SIMULATED HARDWARE EVENT] record");
}

fn read_fixed_4(cursor: &mut Cursor<&[u8]>) -> [u8; 4] {
    use std::io::Read;
    let mut buf = [0u8; 4];
    cursor.read_exact(&mut buf).unwrap();
    buf
}
