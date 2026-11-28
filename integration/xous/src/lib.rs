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
        self.sign_with_key(data, None)
    }

    /// Request a signature over the specified challenge data with a specific key.
    pub fn sign_with_key(
        &mut self,
        data: &[u8],
        key_fingerprint: Option<&str>,
    ) -> Result<SignResponsePayload, BridgeError> {
        let req_payload = serde_json::to_vec(&SignRequestPayload {
            data: data.to_vec(),
            key_fingerprint: key_fingerprint.map(|s| s.to_string()),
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
        self.begin_signing_request_with_key(payload_digest, payload_len, timeout_secs, None)
    }

    /// Begin a pending signing request for a specific key (or active key if None).
    pub fn begin_signing_request_with_key(
        &mut self,
        payload_digest: &str,
        payload_len: usize,
        timeout_secs: u64,
        key_fingerprint: Option<&str>,
    ) -> Result<BeginSigningResponsePayload, BridgeError> {
        self.begin_signing_request_with_key_and_correlation(
            payload_digest,
            payload_len,
            timeout_secs,
            key_fingerprint,
            None,
        )
    }

    /// Begin a pending signing request with optional key fingerprint and correlation ID (v0.7).
    pub fn begin_signing_request_with_key_and_correlation(
        &mut self,
        payload_digest: &str,
        payload_len: usize,
        timeout_secs: u64,
        key_fingerprint: Option<&str>,
        correlation_id: Option<&str>,
    ) -> Result<BeginSigningResponsePayload, BridgeError> {
        let mut req = BeginSigningRequestPayload::new(payload_digest, payload_len, timeout_secs);
        if let Some(fp) = key_fingerprint {
            req = req.with_fingerprint(fp);
        }
        if let Some(cid) = correlation_id {
            req = req.with_correlation_id(cid);
        }
        let req_payload = serde_json::to_vec(&req)?;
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

    /// Atomically claim and burn a one-time 6-digit device code to obtain its challenge.
    pub fn claim_device_code(&mut self, code: &str) -> Result<ChallengeData, BridgeError> {
        let req_payload = serde_json::to_vec(&ClaimDeviceCodePayload {
            code: code.to_string(),
        })?;
        let resp = self.call(Opcode::ClaimDeviceCode, req_payload)?;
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
        let req_payload =
            serde_json::to_vec(&SubmitResponsePayload::new(session_id, round, response))?;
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

    /// Lists all identities currently managed on-chip.
    pub fn list_keys(&mut self) -> Result<ListKeysResponse, BridgeError> {
        let req_payload = serde_json::to_vec(&ListKeysPayload::default())?;
        let resp = self.call(Opcode::ListKeys, req_payload)?;
        let keys_resp: ListKeysResponse = serde_json::from_slice(&resp.payload)?;
        Ok(keys_resp)
    }

    /// Generates a new Ed25519 identity on-chip.
    pub fn generate_key(&mut self, comment: &str) -> Result<GenerateKeyResponse, BridgeError> {
        let req_payload = serde_json::to_vec(&GenerateKeyPayload {
            comment: comment.to_string(),
            token: None,
        })?;
        let resp = self.call(Opcode::GenerateKey, req_payload)?;
        let gen_resp: GenerateKeyResponse = serde_json::from_slice(&resp.payload)?;
        Ok(gen_resp)
    }

    /// Sets the active identity on-chip.
    pub fn set_active_key(
        &mut self,
        fingerprint: &str,
    ) -> Result<SetActiveKeyResponse, BridgeError> {
        let req_payload = serde_json::to_vec(&SetActiveKeyPayload {
            fingerprint: fingerprint.to_string(),
            token: None,
        })?;
        let resp = self.call(Opcode::SetActiveKey, req_payload)?;
        let active_resp: SetActiveKeyResponse = serde_json::from_slice(&resp.payload)?;
        Ok(active_resp)
    }

    /// Deletes a secondary identity from the on-chip keystore.
    pub fn delete_key(&mut self, fingerprint: &str) -> Result<DeleteKeyResponse, BridgeError> {
        let req_payload = serde_json::to_vec(&DeleteKeyPayload {
            fingerprint: fingerprint.to_string(),
            token: None,
        })?;
        let resp = self.call(Opcode::DeleteKey, req_payload)?;
        let del_resp: DeleteKeyResponse = serde_json::from_slice(&resp.payload)?;
        Ok(del_resp)
    }

    /// Retrieves live Dabao hardware telemetry snapshot (v0.7).
    pub fn get_dabao_telemetry(&mut self) -> Result<DabaoSiliconTelemetry, BridgeError> {
        let resp = self.call(Opcode::GetDabaoTelemetry, Vec::new())?;
        let telem: DabaoSiliconTelemetry = serde_json::from_slice(&resp.payload)?;
        Ok(telem)
    }

    /// Simulates hardware tamper on-chip (v0.7).
    pub fn trigger_tamper(
        &mut self,
        reason: &str,
        token: Option<&str>,
    ) -> Result<TriggerTamperResponse, BridgeError> {
        let req_payload = serde_json::to_vec(&TriggerTamperPayload {
            reason: reason.to_string(),
            token: token.map(|s| s.to_string()),
        })?;
        let resp = self.call(Opcode::TriggerTamper, req_payload)?;
        let tamper_resp: TriggerTamperResponse = serde_json::from_slice(&resp.payload)?;
        Ok(tamper_resp)
    }

    /// Resets the Dabao enclave and reprovisions back to baseline factory state (v0.7).
    pub fn reset_enclave(
        &mut self,
        token: Option<&str>,
    ) -> Result<ResetEnclaveResponse, BridgeError> {
        let req_payload = serde_json::to_vec(&ResetEnclavePayload {
            token: token.map(|s| s.to_string()),
        })?;
        let resp = self.call(Opcode::ResetEnclave, req_payload)?;
        let reset_resp: ResetEnclaveResponse = serde_json::from_slice(&resp.payload)?;
        Ok(reset_resp)
    }

    /// Simulates a monotonic counter rollback attack (v0.7).
    pub fn simulate_rollback(
        &mut self,
        target_counter: u64,
        token: Option<&str>,
    ) -> Result<SimulateRollbackResponse, BridgeError> {
        let req_payload = serde_json::to_vec(&SimulateRollbackPayload {
            target_counter,
            token: token.map(|s| s.to_string()),
        })?;
        let resp = self.call(Opcode::SimulateRollback, req_payload)?;
        let rollback_resp: SimulateRollbackResponse = serde_json::from_slice(&resp.payload)?;
        Ok(rollback_resp)
    }

    /// Retrieves correlated event logs with provenance tags (v0.7).
    pub fn get_event_log(
        &mut self,
        correlation_id: Option<&str>,
        limit: Option<usize>,
    ) -> Result<GetEventLogResponse, BridgeError> {
        let req_payload = serde_json::to_vec(&GetEventLogPayload {
            correlation_id: correlation_id.map(|s| s.to_string()),
            limit,
        })?;
        let resp = self.call(Opcode::GetEventLog, req_payload)?;
        let log_resp: GetEventLogResponse = serde_json::from_slice(&resp.payload)?;
        Ok(log_resp)
    }
}
