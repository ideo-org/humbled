use humbled_protocol::*;

#[test]
fn test_wire_framing_all_opcodes() {
    let opcodes = [
        Opcode::Ping,
        Opcode::GetVersion,
        Opcode::GetCapabilities,
        Opcode::GenerateEphemeralIdentity,
        Opcode::GetPublicKey,
        Opcode::Sign,
    ];

    for (i, &op) in opcodes.iter().enumerate() {
        let req_id = (i as u32) + 100;
        let payload = format!("test-payload-for-{:?}", op).into_bytes();
        let req = Request::new(op, req_id, payload.clone()).expect("Request creation");
        let wire = req.to_bytes();

        let parsed = Request::from_bytes(&wire).expect("Request parsing");
        assert_eq!(parsed.version, PROTOCOL_VERSION);
        assert_eq!(parsed.op, op);
        assert_eq!(parsed.req_id, req_id);
        assert_eq!(parsed.payload, payload);
    }
}

#[test]
fn test_wire_framing_boundaries() {
    // Empty payload
    let req_empty = Request::new(Opcode::Ping, 1, Vec::new()).unwrap();
    let parsed_empty = Request::from_bytes(&req_empty.to_bytes()).unwrap();
    assert_eq!(parsed_empty.payload.len(), 0);

    // Max payload length
    let req_max = Request::new(Opcode::Sign, 2, vec![0xaa; MAX_PAYLOAD_LEN]).unwrap();
    let parsed_max = Request::from_bytes(&req_max.to_bytes()).unwrap();
    assert_eq!(parsed_max.payload.len(), MAX_PAYLOAD_LEN);

    // Payload exceeding max length must be rejected
    let req_overflow = Request::new(Opcode::Sign, 3, vec![0xbb; MAX_PAYLOAD_LEN + 1]);
    assert!(matches!(
        req_overflow,
        Err(ProtocolError::PayloadTooLarge(_))
    ));
}

#[test]
fn test_corrupt_wire_headers() {
    let valid_wire = Request::new(Opcode::Ping, 10, b"data".to_vec())
        .unwrap()
        .to_bytes();

    // 1. Truncated header
    assert!(matches!(
        Request::from_bytes(&valid_wire[..HEADER_LEN - 1]),
        Err(ProtocolError::TooShort(_))
    ));

    // 2. Corrupt magic
    let mut bad_magic = valid_wire.clone();
    bad_magic[0] = b'Z';
    assert!(matches!(
        Request::from_bytes(&bad_magic),
        Err(ProtocolError::InvalidMagic { .. })
    ));

    // 3. Unsupported protocol version
    let mut bad_ver = valid_wire.clone();
    bad_ver[4] = 99;
    assert!(matches!(
        Request::from_bytes(&bad_ver),
        Err(ProtocolError::UnsupportedVersion(99))
    ));

    // 4. Incomplete payload body
    let truncated_body = &valid_wire[..valid_wire.len() - 2];
    assert!(matches!(
        Request::from_bytes(truncated_body),
        Err(ProtocolError::IncompletePayload { .. })
    ));
}

#[test]
fn test_response_status_codes() {
    let resp_ok = Response::ok(50, b"ok-data".to_vec()).unwrap();
    assert_eq!(resp_ok.status, StatusCode::Ok);
    let parsed_ok = Response::from_bytes(&resp_ok.to_bytes()).unwrap();
    assert_eq!(parsed_ok.status, StatusCode::Ok);
    assert_eq!(parsed_ok.payload, b"ok-data");

    let resp_err = Response::error(51, "operation failed");
    assert_eq!(resp_err.status, StatusCode::Error);
    let parsed_err = Response::from_bytes(&resp_err.to_bytes()).unwrap();
    assert_eq!(parsed_err.status, StatusCode::Error);
    assert_eq!(parsed_err.payload, b"operation failed");
}
