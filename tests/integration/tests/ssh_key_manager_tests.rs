//! Integration Tests for Humbled SSH Key Manager (Multi-Key On-Chip Keystore)
//!
//! Validates:
//! - Primary key #0 is hardcoded to Dabao static key (`dabao@humbled-chip`)
//! - Primary hardcoded key CANNOT be deleted
//! - Dynamic generation of multiple Ed25519 keys on-chip
//! - Active key selection and switching
//! - Deletion of secondary keys with automatic fallback to primary key
//! - Multi-key identity advertising to OpenSSH agents
//! - Cryptographic signing with specific keys and independent signature verification

use humbled_protocol::*;
use humbled_signer::{SignerError, SignerService};
use humbled_test_support::verify_ssh_wire_signature;

#[test]
fn test_key_manager_primary_hardcoded_invariants() {
    let signer = SignerService::new();

    // 1. Keystore initializes with exactly 1 key (the hardcoded Dabao static key)
    let list_resp = signer.list_keys().expect("list_keys must succeed");
    assert_eq!(
        list_resp.keys.len(),
        1,
        "Must contain exactly 1 initial key"
    );

    let primary = &list_resp.keys[0];
    assert!(primary.is_hardcoded, "Key #0 must be marked as hardcoded");
    assert!(primary.is_active, "Key #0 must be active by default");
    assert_eq!(primary.comment, "dabao@humbled-chip");
    assert_eq!(
        primary.fingerprint,
        "SHA256:bT5+L9uKbDUZSYOoTt3wubfeQz4eGfqPY9xFnClUu5U"
    );
    assert_eq!(
        list_resp.active_fingerprint,
        "SHA256:bT5+L9uKbDUZSYOoTt3wubfeQz4eGfqPY9xFnClUu5U"
    );

    // 2. Primary hardcoded key CANNOT be deleted under any circumstances
    let del_err = signer
        .delete_key("SHA256:bT5+L9uKbDUZSYOoTt3wubfeQz4eGfqPY9xFnClUu5U")
        .expect_err("Deleting hardcoded key MUST be rejected");
    assert_eq!(del_err, SignerError::CannotDeleteHardcodedKey);

    // 3. Keystore must still contain the primary key
    let list_after = signer.list_keys().unwrap();
    assert_eq!(list_after.keys.len(), 1);
    assert_eq!(list_after.keys[0].comment, "dabao@humbled-chip");
}

#[test]
fn test_key_manager_dynamic_multi_key_lifecycle() {
    let signer = SignerService::new();
    signer.set_require_authorization(false); // Direct signing mode for cryptographic verification

    // 1. Generate second key
    let gen2 = signer
        .generate_key("workstation-laptop@humbled")
        .expect("Generate key 2");
    assert!(!gen2.key.is_hardcoded);
    assert!(!gen2.key.is_active);
    assert_eq!(gen2.key.comment, "workstation-laptop@humbled");
    assert_ne!(
        gen2.key.fingerprint,
        "SHA256:bT5+L9uKbDUZSYOoTt3wubfeQz4eGfqPY9xFnClUu5U"
    );

    // 2. Generate third key
    let gen3 = signer
        .generate_key("ci-runner-cluster@prod")
        .expect("Generate key 3");
    assert!(!gen3.key.is_hardcoded);
    assert_eq!(gen3.key.comment, "ci-runner-cluster@prod");

    // 3. Verify all 3 keys are present in keystore
    let list = signer.list_keys().unwrap();
    assert_eq!(list.keys.len(), 3);
    assert_eq!(
        list.active_fingerprint,
        "SHA256:bT5+L9uKbDUZSYOoTt3wubfeQz4eGfqPY9xFnClUu5U"
    );

    // 4. Switch active key to key #2 (workstation-laptop)
    let set_resp = signer
        .set_active_key(&gen2.key.fingerprint)
        .expect("Set active key 2");
    assert!(set_resp.success);
    assert_eq!(set_resp.active_fingerprint, gen2.key.fingerprint);

    let list_switched = signer.list_keys().unwrap();
    assert_eq!(list_switched.active_fingerprint, gen2.key.fingerprint);
    assert!(!list_switched.keys[0].is_active);
    assert!(list_switched.keys[1].is_active);
    assert!(!list_switched.keys[2].is_active);

    // 5. Test signing with active key (which is key #2)
    let payload = b"MULTI-KEY-SIGNING-TEST-DATA-2026";
    let sig2 = signer.sign(payload).expect("Sign with key 2");
    let valid2 =
        verify_ssh_wire_signature(&gen2.key.public_key_raw, payload, &sig2.ssh_signature_blob);
    assert!(valid2, "Signature must verify against key 2's public key");

    // 6. Test targeted signing with primary key #0 via key_fingerprint
    let sig_primary = signer
        .sign_with_key(
            payload,
            Some("SHA256:bT5+L9uKbDUZSYOoTt3wubfeQz4eGfqPY9xFnClUu5U"),
        )
        .expect("Targeted sign with primary key");
    let primary_pub = &list.keys[0].public_key_raw;
    let valid_primary =
        verify_ssh_wire_signature(primary_pub, payload, &sig_primary.ssh_signature_blob);
    assert!(
        valid_primary,
        "Signature must verify against primary key's public key"
    );

    // 7. Test targeted signing with key #3
    let sig3 = signer
        .sign_with_key(payload, Some(&gen3.key.fingerprint))
        .expect("Targeted sign with key 3");
    let valid3 =
        verify_ssh_wire_signature(&gen3.key.public_key_raw, payload, &sig3.ssh_signature_blob);
    assert!(valid3, "Signature must verify against key 3's public key");

    // 8. Delete active key #2: keystore automatically falls back to primary key #0
    let del2 = signer
        .delete_key(&gen2.key.fingerprint)
        .expect("Delete secondary key 2");
    assert!(del2.success);

    let list_after_del = signer.list_keys().unwrap();
    assert_eq!(list_after_del.keys.len(), 2);
    // Active key reset to primary key #0
    assert_eq!(
        list_after_del.active_fingerprint,
        "SHA256:bT5+L9uKbDUZSYOoTt3wubfeQz4eGfqPY9xFnClUu5U"
    );
    assert!(list_after_del.keys[0].is_active);

    // 9. Delete key #3
    signer
        .delete_key(&gen3.key.fingerprint)
        .expect("Delete key 3");
    let list_final = signer.list_keys().unwrap();
    assert_eq!(list_final.keys.len(), 1);
    assert_eq!(list_final.keys[0].comment, "dabao@humbled-chip");
}

#[test]
fn test_key_manager_wire_dispatch_roundtrip() {
    let signer = SignerService::new();

    // 1. Dispatch Opcode::ListKeys
    let req_list = Request::new(Opcode::ListKeys, 100, vec![]).unwrap();
    let resp_list = signer.dispatch(&req_list);
    assert_eq!(resp_list.status, StatusCode::Ok);
    let parsed_list: ListKeysResponse = serde_json::from_slice(&resp_list.payload).unwrap();
    assert_eq!(parsed_list.keys.len(), 1);
    assert_eq!(parsed_list.keys[0].comment, "dabao@humbled-chip");

    // 2. Dispatch Opcode::GenerateKey
    let gen_req_payload = serde_json::to_vec(&GenerateKeyPayload {
        comment: "wire-dispatched-key@humbled".to_string(),
        token: None,
    })
    .unwrap();
    let req_gen = Request::new(Opcode::GenerateKey, 101, gen_req_payload).unwrap();
    let resp_gen = signer.dispatch(&req_gen);
    assert_eq!(resp_gen.status, StatusCode::Ok);
    let parsed_gen: GenerateKeyResponse = serde_json::from_slice(&resp_gen.payload).unwrap();
    assert_eq!(parsed_gen.key.comment, "wire-dispatched-key@humbled");

    // 3. Dispatch Opcode::SetActiveKey
    let set_req_payload = serde_json::to_vec(&SetActiveKeyPayload {
        fingerprint: parsed_gen.key.fingerprint.clone(),
        token: None,
    })
    .unwrap();
    let req_set = Request::new(Opcode::SetActiveKey, 102, set_req_payload).unwrap();
    let resp_set = signer.dispatch(&req_set);
    assert_eq!(resp_set.status, StatusCode::Ok);
    let parsed_set: SetActiveKeyResponse = serde_json::from_slice(&resp_set.payload).unwrap();
    assert_eq!(parsed_set.active_fingerprint, parsed_gen.key.fingerprint);

    // 4. Dispatch Opcode::DeleteKey on hardcoded key -> Error
    let del_hardcoded_payload = serde_json::to_vec(&DeleteKeyPayload {
        fingerprint: "SHA256:bT5+L9uKbDUZSYOoTt3wubfeQz4eGfqPY9xFnClUu5U".to_string(),
        token: None,
    })
    .unwrap();
    let req_del_hardcoded = Request::new(Opcode::DeleteKey, 103, del_hardcoded_payload).unwrap();
    let resp_del_hardcoded = signer.dispatch(&req_del_hardcoded);
    assert_eq!(resp_del_hardcoded.status, StatusCode::Error);
    let err_str = String::from_utf8_lossy(&resp_del_hardcoded.payload);
    assert!(err_str.contains("Cannot delete hardcoded primary key"));

    // 5. Dispatch Opcode::DeleteKey on generated key -> Ok
    let del_gen_payload = serde_json::to_vec(&DeleteKeyPayload {
        fingerprint: parsed_gen.key.fingerprint,
        token: None,
    })
    .unwrap();
    let req_del_gen = Request::new(Opcode::DeleteKey, 104, del_gen_payload).unwrap();
    let resp_del_gen = signer.dispatch(&req_del_gen);
    assert_eq!(resp_del_gen.status, StatusCode::Ok);
}
