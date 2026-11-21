/**
 * Humbled Unified Client Contract Types (PRD v0.3)
 * Shared across apps/web, apps/web2, and simulated ESP32 environments.
 */
export const PROTOCOL_MAGIC = 'HMBL';
export const PROTOCOL_VERSION = 1;
export const MAX_PAYLOAD_LEN = 65536; // 64 KB
export const HEADER_LEN = 14;
export var Opcode;
(function (Opcode) {
    Opcode[Opcode["Ping"] = 0] = "Ping";
    Opcode[Opcode["GetVersion"] = 1] = "GetVersion";
    Opcode[Opcode["GetCapabilities"] = 2] = "GetCapabilities";
    Opcode[Opcode["GenerateIdentity"] = 3] = "GenerateIdentity";
    Opcode[Opcode["GetPublicKey"] = 4] = "GetPublicKey";
    Opcode[Opcode["Sign"] = 5] = "Sign";
    Opcode[Opcode["BeginSigningRequest"] = 6] = "BeginSigningRequest";
    Opcode[Opcode["GetChallenge"] = 7] = "GetChallenge";
    Opcode[Opcode["SubmitResponse"] = 8] = "SubmitResponse";
    Opcode[Opcode["GetSessionStatus"] = 9] = "GetSessionStatus";
    Opcode[Opcode["CancelRequest"] = 10] = "CancelRequest";
})(Opcode || (Opcode = {}));
export var StatusCode;
(function (StatusCode) {
    StatusCode[StatusCode["Ok"] = 0] = "Ok";
    StatusCode[StatusCode["Error"] = 1] = "Error";
})(StatusCode || (StatusCode = {}));
//# sourceMappingURL=types.js.map