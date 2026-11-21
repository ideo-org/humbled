//! Humbled Host-to-Xous Bridge Client and Integration Utilities
//!
//! Provides `HumbledClient` for external host applications (such as the SSH agent adapter)
//! to communicate with the hosted signing service over loopback TCP using framed Humbled messages.

use std::io::{self, BufReader, BufWriter};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicU32, Ordering};
use thiserror::Error;

use humbled_protocol::*;

#[derive(Error, Debug)]
pub enum BridgeError {
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),
    #[error("Protocol error: {0}")]
    Protocol(#[from] ProtocolError),
    #[error("Signer error: {0}")]
    Signer(String),
    #[error("Deserialization error: {0}")]
    Json(#[from] serde_json::Error),
}

pub struct HumbledClient {
    reader: BufReader<TcpStream>,
    writer: BufWriter<TcpStream>,
    next_req_id: AtomicU32,
}

impl HumbledClient {
    /// Connects to a running Humbled signer / bridge service.
    pub fn connect<A: ToSocketAddrs>(addr: A) -> Result<Self, BridgeError> {
        let stream = TcpStream::connect(addr)?;
        stream.set_nodelay(true)?;
        let reader = BufReader::new(stream.try_clone()?);
        let writer = BufWriter::new(stream);
        Ok(Self {
            reader,
            writer,
            next_req_id: AtomicU32::new(1),
        })
    }

    /// Sends a low-level request and awaits the corresponding response.
    pub fn call(&mut self, op: Opcode, payload: Vec<u8>) -> Result<Response, BridgeError> {
        let req_id = self.next_req_id.fetch_add(1, Ordering::SeqCst);
        let req = Request::new(op, req_id, payload)?;
        req.write_to(&mut self.writer)?;

        let resp = Response::read_from(&mut self.reader)?;
        if resp.req_id != req_id {
            return Err(BridgeError::Signer(format!(
                "Mismatched req_id: expected {req_id}, got {}",
                resp.req_id
            )));
        }

        if resp.status == StatusCode::Error {
            let msg = String::from_utf8_lossy(&resp.payload).to_string();
            return Err(BridgeError::Signer(msg));
        }

        Ok(resp)
    }

    /// Ping the service with a sequence payload, asserting echo.
    pub fn ping(&mut self, payload: &[u8]) -> Result<Vec<u8>, BridgeError> {
        let resp = self.call(Opcode::Ping, payload.to_vec())?;
        Ok(resp.payload)
    }

    /// Retrieve service version metadata.
    pub fn get_version(&mut self) -> Result<VersionInfo, BridgeError> {
        let resp = self.call(Opcode::GetVersion, Vec::new())?;
        let ver: VersionInfo = serde_json::from_slice(&resp.payload)?;
        Ok(ver)
    }

    /// Retrieve service capabilities.
    pub fn get_capabilities(&mut self) -> Result<CapabilitiesInfo, BridgeError> {
        let resp = self.call(Opcode::GetCapabilities, Vec::new())?;
        let caps: CapabilitiesInfo = serde_json::from_slice(&resp.payload)?;
        Ok(caps)
    }

    /// Request the signer service to generate a fresh ephemeral identity.
    pub fn generate_identity(&mut self, comment: &str) -> Result<PublicKeyInfo, BridgeError> {
        let resp = self.call(
            Opcode::GenerateEphemeralIdentity,
            comment.as_bytes().to_vec(),
        )?;
        let pk: PublicKeyInfo = serde_json::from_slice(&resp.payload)?;
        Ok(pk)
    }

    /// Query the public key of the active identity.
    pub fn get_public_key(&mut self) -> Result<PublicKeyInfo, BridgeError> {
        let resp = self.call(Opcode::GetPublicKey, Vec::new())?;
        let pk: PublicKeyInfo = serde_json::from_slice(&resp.payload)?;
        Ok(pk)
    }

    /// Request a signature over the specified challenge data.
    pub fn sign(&mut self, data: &[u8]) -> Result<SignResponsePayload, BridgeError> {
        let req_payload = serde_json::to_vec(&SignRequestPayload {
            data: data.to_vec(),
        })?;
        let resp = self.call(Opcode::Sign, req_payload)?;
        let sign_resp: SignResponsePayload = serde_json::from_slice(&resp.payload)?;
        Ok(sign_resp)
    }

    /// Begin a pending signing request bound to a challenge session (v0.2).
    pub fn begin_signing_request(
        &mut self,
        payload_digest: &str,
        payload_len: usize,
        timeout_secs: u64,
    ) -> Result<BeginSigningResponsePayload, BridgeError> {
        let req_payload = serde_json::to_vec(&BeginSigningRequestPayload {
            payload_digest: payload_digest.to_string(),
            payload_len,
            key_type: SSH_KEY_TYPE.to_string(),
            timeout_secs,
        })?;
        let resp = self.call(Opcode::BeginSigningRequest, req_payload)?;
        let begin_resp: BeginSigningResponsePayload = serde_json::from_slice(&resp.payload)?;
        Ok(begin_resp)
    }

    /// Get renderable challenge data for a session (v0.2).
    pub fn get_challenge(&mut self, session_id: &str) -> Result<ChallengeData, BridgeError> {
        let req_payload = serde_json::to_vec(&GetChallengePayload {
            session_id: session_id.to_string(),
        })?;
        let resp = self.call(Opcode::GetChallenge, req_payload)?;
        let chal_resp: ChallengeData = serde_json::from_slice(&resp.payload)?;
        Ok(chal_resp)
    }

    /// Submit a user challenge response (v0.2).
    pub fn submit_response(
        &mut self,
        session_id: &str,
        round: u32,
        response: &str,
    ) -> Result<SubmitResponseResult, BridgeError> {
        let req_payload = serde_json::to_vec(&SubmitResponsePayload {
            session_id: session_id.to_string(),
            round,
            response: response.to_string(),
        })?;
        let resp = self.call(Opcode::SubmitResponse, req_payload)?;
        let sub_resp: SubmitResponseResult = serde_json::from_slice(&resp.payload)?;
        Ok(sub_resp)
    }

    /// Get current status of a signing session (v0.2).
    pub fn get_session_status(
        &mut self,
        session_id: &str,
    ) -> Result<SessionStatusResponse, BridgeError> {
        let req_payload = serde_json::to_vec(&SessionStatusPayload {
            session_id: session_id.to_string(),
        })?;
        let resp = self.call(Opcode::GetSessionStatus, req_payload)?;
        let status_resp: SessionStatusResponse = serde_json::from_slice(&resp.payload)?;
        Ok(status_resp)
    }

    /// Cancel an active signing session (v0.2).
    pub fn cancel_request(
        &mut self,
        session_id: &str,
    ) -> Result<SessionStatusResponse, BridgeError> {
        let req_payload = serde_json::to_vec(&CancelRequestPayload {
            session_id: session_id.to_string(),
        })?;
        let resp = self.call(Opcode::CancelRequest, req_payload)?;
        let cancel_resp: SessionStatusResponse = serde_json::from_slice(&resp.payload)?;
        Ok(cancel_resp)
    }
}
