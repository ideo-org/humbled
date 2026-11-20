use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use humbled_protocol::*;
use std::convert::TryInto;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum VerificationError {
    #[error("Invalid public key length: expected 32 bytes, got {0}")]
    InvalidPublicKeyLength(usize),
    #[error("Invalid signature length: expected 64 bytes, got {0}")]
    InvalidSignatureLength(usize),
    #[error("Invalid public key format: {0}")]
    InvalidPublicKey(#[from] ed25519_dalek::SignatureError),
    #[error("Cryptographic signature verification failed: signature does not match payload")]
    SignatureMismatch,
    #[error("Wire format error: {0}")]
    WireFormat(String),
}

/// Independent Ed25519 signature verifier.
/// Verifies that `signature_bytes` (64 bytes) is a valid Ed25519 signature
/// over `message` using `public_key_bytes` (32 bytes).
pub fn verify_signature_independent(
    public_key_bytes: &[u8],
    message: &[u8],
    signature_bytes: &[u8],
) -> Result<bool, VerificationError> {
    if public_key_bytes.len() != 32 {
        return Err(VerificationError::InvalidPublicKeyLength(
            public_key_bytes.len(),
        ));
    }
    if signature_bytes.len() != 64 {
        return Err(VerificationError::InvalidSignatureLength(
            signature_bytes.len(),
        ));
    }

    let pubkey_array: [u8; 32] = public_key_bytes.try_into().unwrap();
    let verifying_key = VerifyingKey::from_bytes(&pubkey_array)?;

    let sig_array: [u8; 64] = signature_bytes.try_into().unwrap();
    let signature = Signature::from_bytes(&sig_array);

    match verifying_key.verify(message, &signature) {
        Ok(()) => Ok(true),
        Err(_) => Err(VerificationError::SignatureMismatch),
    }
}

/// Verifies an SSH wire-format signature blob.
/// Format: string "ssh-ed25519" (4 bytes len + 11 bytes name) + string signature (4 bytes len + 64 bytes sig).
pub fn verify_ssh_wire_signature(
    public_key_bytes: &[u8],
    message: &[u8],
    ssh_wire_signature: &[u8],
) -> bool {
    if ssh_wire_signature.len() < 4 {
        return false;
    }
    let algo_len = u32::from_be_bytes(ssh_wire_signature[0..4].try_into().unwrap()) as usize;
    if ssh_wire_signature.len() < 4 + algo_len + 4 {
        return false;
    }
    let algo = &ssh_wire_signature[4..4 + algo_len];
    if algo != SSH_KEY_TYPE.as_bytes() {
        return false;
    }

    let sig_offset = 4 + algo_len;
    let sig_len = u32::from_be_bytes(
        ssh_wire_signature[sig_offset..sig_offset + 4]
            .try_into()
            .unwrap(),
    ) as usize;
    if ssh_wire_signature.len() < sig_offset + 4 + sig_len {
        return false;
    }
    let raw_sig = &ssh_wire_signature[sig_offset + 4..sig_offset + 4 + sig_len];
    verify_signature_independent(public_key_bytes, message, raw_sig).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::Signer;
    use ed25519_dalek::SigningKey;
    use rand::rngs::OsRng;

    #[test]
    fn test_independent_verification() {
        let mut csprng = OsRng;
        let signing_key = SigningKey::generate(&mut csprng);
        let verifying_key = signing_key.verifying_key();

        let message = b"SSH authentication challenge payload";
        let signature = signing_key.sign(message);

        assert!(verify_signature_independent(
            verifying_key.as_bytes(),
            message,
            &signature.to_bytes()
        )
        .unwrap());

        // Verification fails if message is tampered
        let tampered_message = b"tampered challenge payload";
        assert!(matches!(
            verify_signature_independent(
                verifying_key.as_bytes(),
                tampered_message,
                &signature.to_bytes()
            ),
            Err(VerificationError::SignatureMismatch)
        ));

        // Verification fails if signature is tampered
        let mut bad_sig = signature.to_bytes();
        bad_sig[0] ^= 0xff;
        assert!(matches!(
            verify_signature_independent(verifying_key.as_bytes(), message, &bad_sig),
            Err(VerificationError::SignatureMismatch)
        ));
    }

    #[test]
    fn test_ssh_wire_verification() {
        let mut csprng = OsRng;
        let signing_key = SigningKey::generate(&mut csprng);
        let verifying_key = signing_key.verifying_key();

        let message = b"SSH wire challenge payload";
        let signature = signing_key.sign(message);
        let wire_sig = encode_ed25519_signature_wire(&signature.to_bytes());

        assert!(verify_ssh_wire_signature(
            verifying_key.as_bytes(),
            message,
            &wire_sig
        ));
    }
}
