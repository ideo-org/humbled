//! Baochip-1x / Dabao Xous OS On-Chip 1P* Enclave Adapter
//!
//! Wraps `DabaoConsoleEnclave` (`services/signer/src/xous_enclave.rs`) for `dabao-console`
//! inside Xous OS (`apps.uf2`), feeding physical Baochip ring-oscillator TRNG entropy before
//! every `1P*` round and enforcing that no signature leaves silicon without full superposition
//! challenge collapse.

pub use humbled_protocol::{encode_hid_packets, HidFrameAssembler, HidFrameError, HID_PACKET_SIZE};
pub use humbled_signer::{DabaoConsoleEnclave, SignerService};

/// Executes a single `humbled <subcommand>` line inside Baochip Xous OS after mixing
/// fresh hardware ring-oscillator TRNG words into the enclave pool.
pub fn dispatch_humbled_line(
    enclave: &mut DabaoConsoleEnclave,
    args: &str,
    hw_trng_words: &[u32],
) -> String {
    enclave.mix_trng_words(hw_trng_words);
    enclave.process_command(args)
}

/// Executes a raw binary `HMBL` request frame inside Baochip Xous OS after mixing
/// fresh hardware ring-oscillator TRNG words into the enclave pool.
pub fn dispatch_hmbl_bytes(
    enclave: &mut DabaoConsoleEnclave,
    frame: &[u8],
    hw_trng_words: &[u32],
) -> Result<Vec<u8>, String> {
    enclave.mix_trng_words(hw_trng_words);
    enclave.dispatch_raw_hmbl(frame)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bao_xous_dispatch_mixes_trng_and_blocks_raw_sign() {
        let mut enclave =
            DabaoConsoleEnclave::with_seed_or_ephemeral(None, &[0x1234_5678, 0x9abc_def0]);
        let info = dispatch_humbled_line(&mut enclave, "info", &[0xCAFE_BABE]);
        assert!(info.starts_with("HUMBLED_INFO:chip=bao1x:os=xous:"));
        assert!(info.contains(":enclave=1p-star"));

        assert_eq!(
            dispatch_humbled_line(&mut enclave, "sign", &[0xDEAD_BEEF]),
            "HUMBLED_ERR:RAW_SIGN_REMOVED_USE_1P_STAR_HMBL"
        );
    }
}
