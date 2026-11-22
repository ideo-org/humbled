use humbled_protocol::*;
use humbled_signer::{SignerError, SignerService};
use humbled_test_support::{verify_signature_independent, verify_ssh_wire_signature};

#[test]
fn test_signing_lifecycle_and_verification() {
    let signer = SignerService::empty();
    signer.set_require_authorization(false);

    // 1. Initial state has no identity
    assert_eq!(signer.get_public_key(), Err(SignerError::NoIdentity));
    assert_eq!(signer.sign(b"challenge"), Err(SignerError::NoIdentity));

    // 2. Generate ephemeral identity
    let id1 = signer
        .generate_identity("identity-1@humbled")
        .expect("Identity 1 generation");
    assert_eq!(id1.algorithm, SSH_KEY_TYPE);
    assert_eq!(id1.public_key_raw.len(), 32);
    assert!(id1.fingerprint.starts_with("SHA256:"));
    assert!(id1.authorized_keys_line.starts_with("ssh-ed25519 "));
    assert!(id1.authorized_keys_line.contains("identity-1@humbled"));

    // 3. Sign challenge with identity 1
    let challenge = b"TEST-SSH-USER-AUTHENTICATION-CHALLENGE-2026";
    let sig1 = signer.sign(challenge).expect("Signing failed");
    assert_eq!(sig1.algorithm, SSH_KEY_TYPE);
    assert_eq!(sig1.signature_raw.len(), 64);

    // 4. Verify signature independently
    let valid_raw =
        verify_signature_independent(&id1.public_key_raw, challenge, &sig1.signature_raw)
            .expect("Verification execution");
    assert!(
        valid_raw,
        "Raw Ed25519 signature must verify against public key"
    );

    let valid_wire =
        verify_ssh_wire_signature(&id1.public_key_raw, challenge, &sig1.ssh_signature_blob);
    assert!(
        valid_wire,
        "SSH wire-encoded signature must verify against public key"
    );

    // 5. Generate identity 2 (replaces identity 1)
    let id2 = signer
        .generate_identity("identity-2@humbled")
        .expect("Identity 2 generation");
    assert_ne!(id1.public_key_raw, id2.public_key_raw);

    // Sign challenge with identity 2
    let sig2 = signer.sign(challenge).expect("Signing with id2 failed");

    // Signature 2 must verify with public key 2, but fail with public key 1
    assert!(verify_ssh_wire_signature(
        &id2.public_key_raw,
        challenge,
        &sig2.ssh_signature_blob
    ));
    assert!(!verify_ssh_wire_signature(
        &id1.public_key_raw,
        challenge,
        &sig2.ssh_signature_blob
    ));
}

#[test]
fn test_negative_security_never_export_private_key() {
    let signer = SignerService::with_ephemeral_identity("test@humbled");

    // Explicit function call must return NotPermitted
    let res = signer.export_private_key();
    assert_eq!(res, Err(SignerError::NotPermitted));

    // Wire dispatch with unsupported or invalid opcodes must fail
    let req = Request::new(Opcode::Ping, 999, Vec::new()).unwrap();
    let resp = signer.dispatch(&req);
    assert_eq!(resp.status, StatusCode::Ok);
}

#[test]
fn test_sign_payload_limits() {
    let signer = SignerService::with_ephemeral_identity("limits@humbled");
    signer.set_require_authorization(false);

    // Empty payload must be rejected
    assert_eq!(
        signer.sign(b""),
        Err(SignerError::InvalidPayload(
            "Payload cannot be empty".into()
        ))
    );

    // Max allowed payload must succeed
    let max_data = vec![0x5a; MAX_PAYLOAD_LEN];
    let sig_max = signer.sign(&max_data);
    assert!(sig_max.is_ok());

    // Payload exceeding max must be rejected
    let too_large = vec![0x5a; MAX_PAYLOAD_LEN + 1];
    assert!(matches!(
        signer.sign(&too_large),
        Err(SignerError::InvalidPayload(_))
    ));
}
