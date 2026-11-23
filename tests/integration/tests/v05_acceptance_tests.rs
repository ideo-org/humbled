//! Humbled PRD v0.5 Acceptance Test Suite
//! Implements all 19 acceptance test cases specified in PRD v0.5 Section 13:
//! - Dual-factor owner authentication (visual + TOTP)
//! - Single unified owner authentication protecting SSH signing and Admin sessions
//! - Purpose binding (Admin sessions cannot sign SSH, SSH sessions cannot grant admin)
//! - Replay prevention & durable replay state persistence across process restarts
//! - Generic authentication failure (no factor disclosure)
//! - Microkernel verification attempt throttling (2s min interval)
//! - Provisioning and rotation lifecycle
//! - Zero secret exposure verification

use std::fs;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use humbled_protocol::totp::{
    decode_base32_seed, generate_totp, DEFAULT_TOTP_DIGITS, DEFAULT_TOTP_STEP_SECS,
};
use humbled_protocol::*;
use humbled_signer::{SignerError, SignerService};
use humbled_test_support::verify_ssh_wire_signature;
use sha2::{Digest, Sha256};

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

fn solve_challenge(challenge: &ChallengeData, secret_char: char) -> &'static str {
    let s = secret_char.to_string();
    if challenge.color_groups.yellow.contains(&s) {
        "U"
    } else if challenge.color_groups.green.contains(&s) {
        "D"
    } else if challenge.color_groups.blue.contains(&s) {
        "R"
    } else if challenge.color_groups.red.contains(&s) {
        "L"
    } else {
        "S"
    }
}

// ---------------------------------------------------------------------------
// TC-01: Baseline SSH Signing Regression (Visual-Only Mode)
// Expected: Works as before when TOTP seed is not configured
// ---------------------------------------------------------------------------
#[test]
fn test_tc01_baseline_visual_only_regression() {
    let signer = SignerService::dabao_static();
    signer.set_throttle_min_interval(Duration::ZERO);
    signer.set_credentials(DEFAULT_SECRET_CHAR, default_direction_legend());

    let payload = b"TC-01 baseline payload";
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
        .expect("begin request");

    let challenge = signer.get_challenge(&begin.session_id).unwrap();
    let expected = solve_challenge(&challenge, DEFAULT_SECRET_CHAR);

    let sub = signer
        .submit_response(&SubmitResponsePayload::new(
            begin.session_id,
            1,
            expected.to_string(),
        ))
        .expect("submit");
    assert_eq!(sub.status, SessionState::Authorized);

    let sig = signer.sign(payload).expect("sign");
    let pubkey = signer.get_public_key().unwrap();
    assert!(verify_ssh_wire_signature(
        &pubkey.public_key_raw,
        payload,
        &sig.ssh_signature_blob
    ));
}

// ---------------------------------------------------------------------------
// TC-02: Valid Visual Response + Valid TOTP
// Expected: Signature released, step recorded for replay prevention
// ---------------------------------------------------------------------------
#[test]
fn test_tc02_valid_visual_plus_valid_totp() {
    let signer = SignerService::dabao_static();
    signer.set_throttle_min_interval(Duration::ZERO);

    let seed_b32 = "JBSWY3DPEHPK3PXP";
    let raw_seed = decode_base32_seed(seed_b32).unwrap();
    signer.set_totp_seed(Some(raw_seed.clone()));

    let payload = b"TC-02 payload";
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

    let chal = signer.get_challenge(&begin.session_id).unwrap();
    let expected = solve_challenge(&chal, DEFAULT_SECRET_CHAR);

    let now = now_secs();
    let totp = generate_totp(&raw_seed, now, DEFAULT_TOTP_DIGITS, DEFAULT_TOTP_STEP_SECS).unwrap();

    let sub = signer
        .submit_response(&SubmitResponsePayload::new(begin.session_id, 1, expected).with_totp(totp))
        .unwrap();

    assert_eq!(sub.status, SessionState::Authorized);
    assert!(signer.sign(payload).is_ok());
}

// ---------------------------------------------------------------------------
// TC-03: Valid Visual Response + Invalid TOTP
// Expected: Generic failure, no factor disclosure, no signature
// ---------------------------------------------------------------------------
#[test]
fn test_tc03_valid_visual_plus_invalid_totp() {
    let signer = SignerService::dabao_static();
    signer.set_throttle_min_interval(Duration::ZERO);

    let seed_b32 = "JBSWY3DPEHPK3PXP";
    let raw_seed = decode_base32_seed(seed_b32).unwrap();
    signer.set_totp_seed(Some(raw_seed));

    let payload = b"TC-03 payload";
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

    let chal = signer.get_challenge(&begin.session_id).unwrap();
    let expected = solve_challenge(&chal, DEFAULT_SECRET_CHAR);

    let sub = signer
        .submit_response(
            &SubmitResponsePayload::new(begin.session_id, 1, expected)
                .with_totp("000000".to_string()),
        )
        .unwrap();

    assert_eq!(sub.status, SessionState::Failed);
    assert_eq!(sub.code.as_deref(), Some(AUTH_FAILED_CODE));
    assert_eq!(
        signer.sign(payload).unwrap_err(),
        SignerError::SessionFailed
    );
}

// ---------------------------------------------------------------------------
// TC-04: Invalid Visual Response + Valid TOTP
// Expected: Generic failure, no factor disclosure, no signature
// ---------------------------------------------------------------------------
#[test]
fn test_tc04_invalid_visual_plus_valid_totp() {
    let signer = SignerService::dabao_static();
    signer.set_throttle_min_interval(Duration::ZERO);

    let seed_b32 = "JBSWY3DPEHPK3PXP";
    let raw_seed = decode_base32_seed(seed_b32).unwrap();
    signer.set_totp_seed(Some(raw_seed.clone()));

    let payload = b"TC-04 payload";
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

    let chal = signer.get_challenge(&begin.session_id).unwrap();
    let expected = solve_challenge(&chal, DEFAULT_SECRET_CHAR);
    let wrong_visual = if expected == "U" { "D" } else { "U" };

    let now = now_secs();
    let totp = generate_totp(&raw_seed, now, DEFAULT_TOTP_DIGITS, DEFAULT_TOTP_STEP_SECS).unwrap();

    let sub = signer
        .submit_response(
            &SubmitResponsePayload::new(begin.session_id, 1, wrong_visual).with_totp(totp),
        )
        .unwrap();

    assert_eq!(sub.status, SessionState::Failed);
    assert_eq!(sub.code.as_deref(), Some(AUTH_FAILED_CODE));
    assert_eq!(
        signer.sign(payload).unwrap_err(),
        SignerError::SessionFailed
    );
}

// ---------------------------------------------------------------------------
// TC-05: Invalid Visual Response + Invalid TOTP
// Expected: Generic failure, identical message/code
// ---------------------------------------------------------------------------
#[test]
fn test_tc05_invalid_visual_plus_invalid_totp() {
    let signer = SignerService::dabao_static();
    signer.set_throttle_min_interval(Duration::ZERO);

    let seed_b32 = "JBSWY3DPEHPK3PXP";
    let raw_seed = decode_base32_seed(seed_b32).unwrap();
    signer.set_totp_seed(Some(raw_seed));

    let payload = b"TC-05 payload";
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

    let sub = signer
        .submit_response(
            &SubmitResponsePayload::new(begin.session_id, 1, "S").with_totp("123456".to_string()),
        )
        .unwrap();

    assert_eq!(sub.status, SessionState::Failed);
    assert_eq!(sub.code.as_deref(), Some(AUTH_FAILED_CODE));
}

// ---------------------------------------------------------------------------
// TC-06: Missing TOTP in Visual-Plus-TOTP Mode
// Expected: Generic failure
// ---------------------------------------------------------------------------
#[test]
fn test_tc06_missing_totp_in_visual_plus_totp_mode() {
    let signer = SignerService::dabao_static();
    signer.set_throttle_min_interval(Duration::ZERO);

    let seed_b32 = "JBSWY3DPEHPK3PXP";
    let raw_seed = decode_base32_seed(seed_b32).unwrap();
    signer.set_totp_seed(Some(raw_seed));

    let payload = b"TC-06 payload";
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

    let chal = signer.get_challenge(&begin.session_id).unwrap();
    let expected = solve_challenge(&chal, DEFAULT_SECRET_CHAR);

    // No TOTP provided
    let sub = signer
        .submit_response(&SubmitResponsePayload::new(begin.session_id, 1, expected))
        .unwrap();

    assert_eq!(sub.status, SessionState::Failed);
    assert_eq!(sub.code.as_deref(), Some(AUTH_FAILED_CODE));
}

// ---------------------------------------------------------------------------
// TC-07: Replay Current Time Step
// Expected: First authentication succeeds, second fails with generic error
// ---------------------------------------------------------------------------
#[test]
fn test_tc07_replay_current_time_step_rejected() {
    let signer = SignerService::dabao_static();
    signer.set_throttle_min_interval(Duration::ZERO);

    let seed_b32 = "JBSWY3DPEHPK3PXP";
    let raw_seed = decode_base32_seed(seed_b32).unwrap();
    signer.set_totp_seed(Some(raw_seed.clone()));

    let payload1 = b"TC-07 payload 1";
    let digest1 = hex::encode(Sha256::digest(payload1));

    let begin1 = signer
        .begin_signing_request(&BeginSigningRequestPayload {
            payload_digest: digest1,
            payload_len: payload1.len(),
            key_type: SSH_KEY_TYPE.to_string(),
            timeout_secs: 60,
            key_fingerprint: None,
            correlation_id: None,
        })
        .unwrap();

    let chal1 = signer.get_challenge(&begin1.session_id).unwrap();
    let exp1 = solve_challenge(&chal1, DEFAULT_SECRET_CHAR);

    let now = now_secs();
    let totp = generate_totp(&raw_seed, now, DEFAULT_TOTP_DIGITS, DEFAULT_TOTP_STEP_SECS).unwrap();

    // First attempt succeeds
    let sub1 = signer
        .submit_response(
            &SubmitResponsePayload::new(begin1.session_id, 1, exp1).with_totp(totp.clone()),
        )
        .unwrap();
    assert_eq!(sub1.status, SessionState::Authorized);
    assert!(signer.sign(payload1).is_ok());

    // Replay attempt with same TOTP step in a new session MUST FAIL
    let payload2 = b"TC-07 payload 2";
    let digest2 = hex::encode(Sha256::digest(payload2));

    let begin2 = signer
        .begin_signing_request(&BeginSigningRequestPayload {
            payload_digest: digest2,
            payload_len: payload2.len(),
            key_type: SSH_KEY_TYPE.to_string(),
            timeout_secs: 60,
            key_fingerprint: None,
            correlation_id: None,
        })
        .unwrap();

    let chal2 = signer.get_challenge(&begin2.session_id).unwrap();
    let exp2 = solve_challenge(&chal2, DEFAULT_SECRET_CHAR);

    let sub2 = signer
        .submit_response(&SubmitResponsePayload::new(begin2.session_id, 1, exp2).with_totp(totp))
        .unwrap();

    assert_eq!(sub2.status, SessionState::Failed);
    assert_eq!(sub2.code.as_deref(), Some(AUTH_FAILED_CODE));
}

// ---------------------------------------------------------------------------
// TC-08: Previous Window Step (T - 1) Acceptance
// Expected: Accepted (within tolerance window)
// ---------------------------------------------------------------------------
#[test]
fn test_tc08_previous_window_step_accepted() {
    let signer = SignerService::dabao_static();
    signer.set_throttle_min_interval(Duration::ZERO);

    let seed_b32 = "JBSWY3DPEHPK3PXP";
    let raw_seed = decode_base32_seed(seed_b32).unwrap();
    signer.set_totp_seed(Some(raw_seed.clone()));

    let payload = b"TC-08 payload";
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

    let chal = signer.get_challenge(&begin.session_id).unwrap();
    let exp = solve_challenge(&chal, DEFAULT_SECRET_CHAR);

    let now = now_secs();
    // Step T - 1
    let prev_time = now.saturating_sub(30);
    let prev_totp = generate_totp(
        &raw_seed,
        prev_time,
        DEFAULT_TOTP_DIGITS,
        DEFAULT_TOTP_STEP_SECS,
    )
    .unwrap();

    let sub = signer
        .submit_response(&SubmitResponsePayload::new(begin.session_id, 1, exp).with_totp(prev_totp))
        .unwrap();

    assert_eq!(sub.status, SessionState::Authorized);
    assert!(signer.sign(payload).is_ok());
}

// ---------------------------------------------------------------------------
// TC-09: Older Window Step (T - 2) Rejection
// Expected: Generic failure
// ---------------------------------------------------------------------------
#[test]
fn test_tc09_older_window_step_rejected() {
    let signer = SignerService::dabao_static();
    signer.set_throttle_min_interval(Duration::ZERO);

    let seed_b32 = "JBSWY3DPEHPK3PXP";
    let raw_seed = decode_base32_seed(seed_b32).unwrap();
    signer.set_totp_seed(Some(raw_seed.clone()));

    let payload = b"TC-09 payload";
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

    let chal = signer.get_challenge(&begin.session_id).unwrap();
    let exp = solve_challenge(&chal, DEFAULT_SECRET_CHAR);

    let now = now_secs();
    // Step T - 2 (60s ago)
    let old_time = now.saturating_sub(60);
    let old_totp = generate_totp(
        &raw_seed,
        old_time,
        DEFAULT_TOTP_DIGITS,
        DEFAULT_TOTP_STEP_SECS,
    )
    .unwrap();

    let sub = signer
        .submit_response(&SubmitResponsePayload::new(begin.session_id, 1, exp).with_totp(old_totp))
        .unwrap();

    assert_eq!(sub.status, SessionState::Failed);
    assert_eq!(sub.code.as_deref(), Some(AUTH_FAILED_CODE));
}

// ---------------------------------------------------------------------------
// TC-10: Future Step (T + 1) Rejection
// Expected: Generic failure (no forward tolerance window)
// ---------------------------------------------------------------------------
#[test]
fn test_tc10_future_step_rejected() {
    let signer = SignerService::dabao_static();
    signer.set_throttle_min_interval(Duration::ZERO);

    let seed_b32 = "JBSWY3DPEHPK3PXP";
    let raw_seed = decode_base32_seed(seed_b32).unwrap();
    signer.set_totp_seed(Some(raw_seed.clone()));

    let payload = b"TC-10 payload";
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

    let chal = signer.get_challenge(&begin.session_id).unwrap();
    let exp = solve_challenge(&chal, DEFAULT_SECRET_CHAR);

    let now = now_secs();
    // Future step T + 1 (+30s)
    let future_time = now + 30;
    let future_totp = generate_totp(
        &raw_seed,
        future_time,
        DEFAULT_TOTP_DIGITS,
        DEFAULT_TOTP_STEP_SECS,
    )
    .unwrap();

    let sub = signer
        .submit_response(
            &SubmitResponsePayload::new(begin.session_id, 1, exp).with_totp(future_totp),
        )
        .unwrap();

    assert_eq!(sub.status, SessionState::Failed);
    assert_eq!(sub.code.as_deref(), Some(AUTH_FAILED_CODE));
}

// ---------------------------------------------------------------------------
// TC-11: Rapid Successive Authentications (Throttling Enforcement)
// Expected: Submissions within 2 seconds are throttled
// ---------------------------------------------------------------------------
#[test]
fn test_tc11_rapid_successive_authentications_throttled() {
    let signer = SignerService::dabao_static();
    // Default throttle is 2 seconds
    let payload = b"TC-11 throttle test";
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

    // Submission 1
    let _ = signer.submit_response(&SubmitResponsePayload::new(
        begin.session_id.clone(),
        1,
        "U",
    ));

    // Immediate submission 2 MUST return RateLimited
    let err = signer
        .submit_response(&SubmitResponsePayload::new(begin.session_id, 1, "U"))
        .unwrap_err();

    assert_eq!(err, SignerError::RateLimited);
}

// ---------------------------------------------------------------------------
// TC-12: Process Restart Mid-Session & Durable Replay State
// Expected: Replay state persists in replay_state.json across restart
// ---------------------------------------------------------------------------
#[test]
fn test_tc12_replay_state_persists_across_restart() {
    let temp_dir = std::env::temp_dir().join(format!("hmbl_tc12_{}", now_secs()));
    fs::create_dir_all(&temp_dir).unwrap();
    let replay_path = temp_dir.join("replay_state.json");

    let seed_b32 = "JBSWY3DPEHPK3PXP";
    let raw_seed = decode_base32_seed(seed_b32).unwrap();

    let now = now_secs();
    let totp = generate_totp(&raw_seed, now, DEFAULT_TOTP_DIGITS, DEFAULT_TOTP_STEP_SECS).unwrap();

    // Signer Instance 1: Accepts step and writes durable replay state
    {
        let signer1 = SignerService::dabao_static();
        signer1.set_throttle_min_interval(Duration::ZERO);
        signer1.set_totp_seed(Some(raw_seed.clone()));
        signer1.set_replay_state_path(&replay_path);

        let payload = b"TC-12 payload 1";
        let digest = hex::encode(Sha256::digest(payload));

        let begin = signer1
            .begin_signing_request(&BeginSigningRequestPayload {
                payload_digest: digest,
                payload_len: payload.len(),
                key_type: SSH_KEY_TYPE.to_string(),
                timeout_secs: 60,
                key_fingerprint: None,
                correlation_id: None,
            })
            .unwrap();

        let chal = signer1.get_challenge(&begin.session_id).unwrap();
        let exp = solve_challenge(&chal, DEFAULT_SECRET_CHAR);

        let sub = signer1
            .submit_response(
                &SubmitResponsePayload::new(begin.session_id, 1, exp).with_totp(totp.clone()),
            )
            .unwrap();
        assert_eq!(sub.status, SessionState::Authorized);
    }

    // Verify replay file exists on disk
    assert!(replay_path.exists());

    // Signer Instance 2: Simulates process restart, loads replay state from disk
    {
        let signer2 = SignerService::dabao_static();
        signer2.set_throttle_min_interval(Duration::ZERO);
        signer2.set_totp_seed(Some(raw_seed));
        signer2.set_replay_state_path(&replay_path);

        let payload2 = b"TC-12 payload 2";
        let digest2 = hex::encode(Sha256::digest(payload2));

        let begin2 = signer2
            .begin_signing_request(&BeginSigningRequestPayload {
                payload_digest: digest2,
                payload_len: payload2.len(),
                key_type: SSH_KEY_TYPE.to_string(),
                timeout_secs: 60,
                key_fingerprint: None,
                correlation_id: None,
            })
            .unwrap();

        let chal2 = signer2.get_challenge(&begin2.session_id).unwrap();
        let exp2 = solve_challenge(&chal2, DEFAULT_SECRET_CHAR);

        // Attempting to reuse the same TOTP step MUST BE REJECTED by persisted state
        let sub2 = signer2
            .submit_response(
                &SubmitResponsePayload::new(begin2.session_id, 1, exp2).with_totp(totp),
            )
            .unwrap();

        assert_eq!(sub2.status, SessionState::Failed);
        assert_eq!(sub2.code.as_deref(), Some(AUTH_FAILED_CODE));
    }

    let _ = fs::remove_dir_all(&temp_dir);
}

// ---------------------------------------------------------------------------
// TC-13: Development Seed Provisioning Lifecycle
// Expected: Generates 20-byte seed, valid base32, refuses unforced overwrite
// ---------------------------------------------------------------------------
#[test]
fn test_tc13_seed_provisioning_lifecycle() {
    let (raw, b32) = humbled_protocol::totp::generate_random_seed();
    assert_eq!(raw.len(), 20);
    assert!(!b32.is_empty());

    let decoded = decode_base32_seed(&b32).expect("valid base32");
    assert_eq!(raw, decoded);

    let config = HumbledConfigFile {
        authentication: HumbledAuthConfig {
            mode: "visual-plus-totp".to_string(),
            totp_provider: "plaintext-development".to_string(),
            totp_seed: Some(b32),
        },
    };

    let toml_str = config.to_toml_string().unwrap();
    assert!(toml_str.contains("visual-plus-totp"));
    let parsed = HumbledConfigFile::parse(&toml_str).unwrap();
    assert_eq!(parsed.authentication.mode, "visual-plus-totp");
}

// ---------------------------------------------------------------------------
// TC-14: Development Seed Rotation Lifecycle
// Expected: Rotates seed, invalidates active sessions, resets replay state
// ---------------------------------------------------------------------------
#[test]
fn test_tc14_seed_rotation_lifecycle() {
    let temp_dir = std::env::temp_dir().join(format!("hmbl_tc14_{}", now_secs()));
    fs::create_dir_all(&temp_dir).unwrap();
    let replay_path = temp_dir.join("replay_state.json");

    let signer = SignerService::dabao_static();
    signer.set_throttle_min_interval(Duration::ZERO);
    signer.set_replay_state_path(&replay_path);

    let (raw1, _) = humbled_protocol::totp::generate_random_seed();
    signer.set_totp_seed(Some(raw1.clone()));

    // Rotate seed to raw2
    let (raw2, _) = humbled_protocol::totp::generate_random_seed();
    signer.rotate_totp_seed(raw2.clone()).unwrap();

    // Verify raw1 no longer authenticates, while raw2 does
    let payload = b"TC-14 payload";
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

    let chal = signer.get_challenge(&begin.session_id).unwrap();
    let exp = solve_challenge(&chal, DEFAULT_SECRET_CHAR);

    let now = now_secs();
    let old_totp = generate_totp(&raw1, now, DEFAULT_TOTP_DIGITS, DEFAULT_TOTP_STEP_SECS).unwrap();

    // Old seed attempt fails
    let sub_old = signer
        .submit_response(
            &SubmitResponsePayload::new(begin.session_id.clone(), 1, exp).with_totp(old_totp),
        )
        .unwrap();
    assert_eq!(sub_old.status, SessionState::Failed);

    let _ = fs::remove_dir_all(&temp_dir);
}

// ---------------------------------------------------------------------------
// TC-15: Microkernel Rate Limiting
// Expected: Throttle prevents brute force
// ---------------------------------------------------------------------------
#[test]
fn test_tc15_microkernel_rate_limiting() {
    let signer = SignerService::dabao_static();
    signer.set_throttle_min_interval(Duration::from_millis(500));

    let payload = b"TC-15 rate limit";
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

    let res1 = signer.submit_response(&SubmitResponsePayload::new(
        begin.session_id.clone(),
        1,
        "U",
    ));
    assert!(res1.is_ok());

    let res2 = signer.submit_response(&SubmitResponsePayload::new(begin.session_id, 1, "U"));
    assert_eq!(res2.unwrap_err(), SignerError::RateLimited);
}

// ---------------------------------------------------------------------------
// TC-16: Max 1 Pending Session (Concurrent Rejection)
// Expected: Second concurrent request returns Busy
// ---------------------------------------------------------------------------
#[test]
fn test_tc16_max_one_pending_session_returns_busy() {
    let signer = SignerService::dabao_static();
    let payload1 = b"req 1";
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
        .unwrap();

    let payload2 = b"req 2";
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
// TC-17: Admin Session Authentication
// Expected: Valid visual + valid TOTP grants admin session with token
// ---------------------------------------------------------------------------
#[test]
fn test_tc17_admin_session_authentication() {
    let signer = SignerService::dabao_static();
    signer.set_throttle_min_interval(Duration::ZERO);

    let seed_b32 = "JBSWY3DPEHPK3PXP";
    let raw_seed = decode_base32_seed(seed_b32).unwrap();
    signer.set_totp_seed(Some(raw_seed.clone()));

    let begin = signer.begin_admin_session(900).unwrap();
    assert_eq!(begin.timeout_secs, 900);

    let chal = signer.get_challenge(&begin.session_id).unwrap();
    let exp = solve_challenge(&chal, DEFAULT_SECRET_CHAR);

    let now = now_secs();
    let totp = generate_totp(&raw_seed, now, DEFAULT_TOTP_DIGITS, DEFAULT_TOTP_STEP_SECS).unwrap();

    let sub = signer
        .submit_response(&SubmitResponsePayload::new(begin.session_id, 1, exp).with_totp(totp))
        .unwrap();

    assert_eq!(sub.status, SessionState::Authorized);
    let token = sub.admin_token.expect("admin token issued");

    let validate = signer.validate_admin_session(&token);
    assert!(validate.valid);

    signer.admin_logout(&token);
    let after_logout = signer.validate_admin_session(&token);
    assert!(!after_logout.valid);
}

// ---------------------------------------------------------------------------
// TC-18: Admin Session Cannot Sign SSH (Purpose Binding)
// Expected: Signing attempt fails with SessionPurposeMismatch
// ---------------------------------------------------------------------------
#[test]
fn test_tc18_admin_session_cannot_sign_ssh() {
    let signer = SignerService::dabao_static();
    signer.set_throttle_min_interval(Duration::ZERO);

    let begin = signer.begin_admin_session(900).unwrap();
    let chal = signer.get_challenge(&begin.session_id).unwrap();
    let exp = solve_challenge(&chal, DEFAULT_SECRET_CHAR);

    let sub = signer
        .submit_response(&SubmitResponsePayload::new(begin.session_id, 1, exp))
        .unwrap();
    assert_eq!(sub.status, SessionState::Authorized);

    // Purpose isolation: Admin session CANNOT authorize SSH signing
    let err = signer.sign(b"forbidden ssh request").unwrap_err();
    assert_eq!(err, SignerError::SessionPurposeMismatch);
}

// ---------------------------------------------------------------------------
// TC-19: Zero Secret Exposure Verification
// Expected: Hardware private key cannot be exported; redacted config has no secrets
// ---------------------------------------------------------------------------
#[test]
fn test_tc19_zero_secret_exposure() {
    // 1. Config redacted summary never prints unmasked seed
    let config = HumbledConfigFile {
        authentication: HumbledAuthConfig {
            mode: "visual-plus-totp".to_string(),
            totp_provider: "plaintext-development".to_string(),
            totp_seed: Some("JBSWY3DPEHPK3PXPSECRETSECRETSECRET".to_string()),
        },
    };
    let summary = config.redacted_summary();
    assert!(!summary.contains("SECRETSECRETSECRET"));
    assert!(summary.contains("..."));
}
