//! Binary HMBL-over-USB-HID 64-byte packet framing (`HMBL-HID` v1).
//!
//! Replaces `dabao-console` text REPL hex-chunking (`hmbl_rx`/`hmbl_tx`) with
//! direct 64-byte USB HID report framing compatible with:
//! - Baochip-1x `usb_bao1x::UsbHid` (`RawFidoReport`, 64-byte packets, usage page `0xF1D0`)
//! - Desktop `hidapi` (`DabaoHidHardware`)
//! - Browser WebHID (`navigator.hid`)

use core::fmt;

/// USB HID report payload size for Baochip `RawFidoReport`.
pub const HID_PACKET_SIZE: usize = 64;

/// 2-byte channel prefix `"HM"` distinguishing HMBL-HID frames from CTAPHID (`0xFF..`).
pub const HMBL_HID_CHANNEL: [u8; 2] = [0x48, 0x4D];

/// Packet type tag for HMBL binary frame chunks.
pub const HMBL_HID_TAG: u8 = 0x05;

/// Header size for the initial (`seq = 0`) packet:
/// `[channel(2), tag(1), seq(2), total_len_be(4)]` = 9 bytes.
pub const HID_INIT_HEADER_LEN: usize = 9;

/// Header size for continuation (`seq > 0`) packets:
/// `[channel(2), tag(1), seq(2)]` = 5 bytes.
pub const HID_CONT_HEADER_LEN: usize = 5;

/// Maximum HMBL payload bytes carried in the initial (`seq = 0`) packet.
pub const HID_INIT_DATA_LEN: usize = HID_PACKET_SIZE - HID_INIT_HEADER_LEN; // 55 bytes

/// Maximum HMBL payload bytes carried in each continuation (`seq > 0`) packet.
pub const HID_CONT_DATA_LEN: usize = HID_PACKET_SIZE - HID_CONT_HEADER_LEN; // 59 bytes

/// Maximum assembled HMBL frame size (14-byte HMBL header + 64 KiB payload).
pub const MAX_HID_FRAME_LEN: usize = crate::HEADER_LEN + crate::MAX_PAYLOAD_LEN;

/// Baochip Dabao USB VID/PID and FIDO/HID usage page.
pub const BAOCHIP_DABAO_VID: u16 = 0x1D50;
pub const BAOCHIP_DABAO_PID: u16 = 0x6197;
pub const BAOCHIP_HID_USAGE_PAGE: u16 = 0xF1D0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HidFrameError {
    FrameTooLarge(usize),
    InvalidChannel([u8; 2]),
    UnexpectedTag(u8),
    UnexpectedSequence { expected: u16, actual: u16 },
    MissingInitPacket,
    ZeroLengthFrame,
}

impl fmt::Display for HidFrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FrameTooLarge(n) => write!(f, "HMBL-HID frame too large: {n} bytes"),
            Self::InvalidChannel(ch) => write!(f, "Invalid HMBL-HID channel: {ch:02x?}"),
            Self::UnexpectedTag(tag) => write!(f, "Unexpected HMBL-HID tag: 0x{tag:02x}"),
            Self::UnexpectedSequence { expected, actual } => {
                write!(
                    f,
                    "Unexpected HMBL-HID seq: expected {expected}, got {actual}"
                )
            }
            Self::MissingInitPacket => write!(f, "Received continuation packet before init packet"),
            Self::ZeroLengthFrame => write!(f, "HMBL-HID init packet declared 0-byte frame"),
        }
    }
}

impl std::error::Error for HidFrameError {}

/// Encodes a complete binary `HMBL` frame into 64-byte USB HID packets.
pub fn encode_hid_packets(frame: &[u8]) -> Result<Vec<[u8; HID_PACKET_SIZE]>, HidFrameError> {
    if frame.is_empty() {
        return Err(HidFrameError::ZeroLengthFrame);
    }
    if frame.len() > MAX_HID_FRAME_LEN {
        return Err(HidFrameError::FrameTooLarge(frame.len()));
    }

    let mut packets = Vec::new();
    let total_len = frame.len() as u32;

    // Initial packet (seq = 0)
    let mut first = [0u8; HID_PACKET_SIZE];
    first[0..2].copy_from_slice(&HMBL_HID_CHANNEL);
    first[2] = HMBL_HID_TAG;
    first[3..5].copy_from_slice(&0u16.to_be_bytes());
    first[5..9].copy_from_slice(&total_len.to_be_bytes());

    let first_chunk = frame.len().min(HID_INIT_DATA_LEN);
    first[HID_INIT_HEADER_LEN..HID_INIT_HEADER_LEN + first_chunk]
        .copy_from_slice(&frame[..first_chunk]);
    packets.push(first);

    // Continuation packets (seq = 1..)
    let mut offset = first_chunk;
    let mut seq: u16 = 1;
    while offset < frame.len() {
        let mut pkt = [0u8; HID_PACKET_SIZE];
        pkt[0..2].copy_from_slice(&HMBL_HID_CHANNEL);
        pkt[2] = HMBL_HID_TAG;
        pkt[3..5].copy_from_slice(&seq.to_be_bytes());

        let chunk = (frame.len() - offset).min(HID_CONT_DATA_LEN);
        pkt[HID_CONT_HEADER_LEN..HID_CONT_HEADER_LEN + chunk]
            .copy_from_slice(&frame[offset..offset + chunk]);
        packets.push(pkt);

        offset += chunk;
        seq = seq
            .checked_add(1)
            .ok_or(HidFrameError::FrameTooLarge(frame.len()))?;
    }

    Ok(packets)
}

/// Stateful reassembler for incoming 64-byte `HMBL-HID` packets.
#[derive(Debug, Default)]
pub struct HidFrameAssembler {
    expected_len: usize,
    next_seq: u16,
    buf: Vec<u8>,
    active: bool,
}

impl HidFrameAssembler {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reset(&mut self) {
        self.expected_len = 0;
        self.next_seq = 0;
        self.buf.clear();
        self.active = false;
    }

    /// Feeds one 64-byte HID packet. Returns `Ok(Some(frame))` once all bytes
    /// of the frame have been reassembled, or `Ok(None)` if more packets are needed.
    pub fn push_packet(
        &mut self,
        pkt: &[u8; HID_PACKET_SIZE],
    ) -> Result<Option<Vec<u8>>, HidFrameError> {
        let ch = [pkt[0], pkt[1]];
        if ch != HMBL_HID_CHANNEL {
            return Err(HidFrameError::InvalidChannel(ch));
        }
        let tag = pkt[2];
        if tag != HMBL_HID_TAG {
            return Err(HidFrameError::UnexpectedTag(tag));
        }
        let seq = u16::from_be_bytes([pkt[3], pkt[4]]);

        if seq == 0 {
            let total_len = u32::from_be_bytes([pkt[5], pkt[6], pkt[7], pkt[8]]) as usize;
            if total_len == 0 {
                self.reset();
                return Err(HidFrameError::ZeroLengthFrame);
            }
            if total_len > MAX_HID_FRAME_LEN {
                self.reset();
                return Err(HidFrameError::FrameTooLarge(total_len));
            }
            self.buf.clear();
            self.buf.reserve(total_len);
            let take = total_len.min(HID_INIT_DATA_LEN);
            self.buf
                .extend_from_slice(&pkt[HID_INIT_HEADER_LEN..HID_INIT_HEADER_LEN + take]);
            if self.buf.len() >= total_len {
                let done = std::mem::take(&mut self.buf);
                self.reset();
                return Ok(Some(done));
            }
            self.expected_len = total_len;
            self.next_seq = 1;
            self.active = true;
            return Ok(None);
        }

        if !self.active {
            return Err(HidFrameError::MissingInitPacket);
        }
        if seq != self.next_seq {
            let expected = self.next_seq;
            self.reset();
            return Err(HidFrameError::UnexpectedSequence {
                expected,
                actual: seq,
            });
        }

        let remaining = self.expected_len.saturating_sub(self.buf.len());
        let take = remaining.min(HID_CONT_DATA_LEN);
        self.buf
            .extend_from_slice(&pkt[HID_CONT_HEADER_LEN..HID_CONT_HEADER_LEN + take]);
        self.next_seq = self.next_seq.saturating_add(1);

        if self.buf.len() >= self.expected_len {
            let done = std::mem::take(&mut self.buf);
            self.reset();
            Ok(Some(done))
        } else {
            Ok(None)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_single_and_multi_packet_frames() {
        for len in [1usize, 14, 55, 56, 114, 512, 4096] {
            let frame: Vec<u8> = (0..len)
                .map(|i| (i.wrapping_mul(31) ^ 0xA5) as u8)
                .collect();
            let pkts = encode_hid_packets(&frame).expect("encode");
            let mut asm = HidFrameAssembler::new();
            let mut out = None;
            for pkt in pkts {
                assert!(out.is_none());
                out = asm.push_packet(&pkt).expect("push");
            }
            assert_eq!(out.expect("reassembled"), frame);
        }
    }

    #[test]
    fn rejects_bad_channel_or_sequence() {
        let mut asm = HidFrameAssembler::new();
        let mut bad = [0u8; HID_PACKET_SIZE];
        bad[0..2].copy_from_slice(b"XX");
        assert!(matches!(
            asm.push_packet(&bad),
            Err(HidFrameError::InvalidChannel(_))
        ));

        let frame = vec![0x42u8; 200];
        let pkts = encode_hid_packets(&frame).unwrap();
        assert!(asm.push_packet(&pkts[0]).unwrap().is_none());
        // Skip seq 1 and feed seq 2
        assert!(matches!(
            asm.push_packet(&pkts[2]),
            Err(HidFrameError::UnexpectedSequence {
                expected: 1,
                actual: 2
            })
        ));
    }
}
