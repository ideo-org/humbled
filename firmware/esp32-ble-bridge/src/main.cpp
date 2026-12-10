/**
 * Humbled: ESP32 BLE GATT <-> Baochip Dabao UART2 Bridge
 *
 * Pinout (3.3V TTL):
 *   ESP32 GPIO 4  (D4,  TX) ---> Baochip Dabao PB13 (Uart2 RX)
 *   ESP32 GPIO 2  (D2,  RX) <--- Baochip Dabao PB14 (Uart2 TX)
 *   ESP32 GND               <--> Baochip Dabao GND
 *   ESP32 GPIO 15 (D15)     <--> Baochip Dabao PC0
 *
 * UART2 Baud: 1,000,000 baud 8N1 (matching bao1x_api::UART_BAUD)
 *
 * BLE GATT Spec (docs/protocols/v1.1.0-ble-spec.md):
 *   Service UUID: 7a540001-686d-626c-6564-313130000001
 *   RX Char UUID: 7a540001-686d-626c-6564-313130000002 (Write / Write NR)
 *   TX Char UUID: 7a540001-686d-626c-6564-313130000003 (Notify / Read)
 *   STATUS  UUID: 7a540001-686d-626c-6564-313130000004 (Read / Notify)
 */

// Git-describe version injected at build time (e.g., "v1.4.0-9-g4f083b3")
#ifndef HUMBLED_VERSION
#define HUMBLED_VERSION "v1.4.0-dev"
#endif

#include <Arduino.h>
#include <BLE.h>
#include "soc/soc.h"
#include "soc/rtc_cntl_reg.h"
#include <cstring>
#include <string>
#include <vector>

#define BLE_DEVICE_NAME       "Humbled-ESP32-BLE"
#define BLE_SERVICE_UUID      "7a540001-686d-626c-6564-313130000001"
#define BLE_RX_CHAR_UUID      "7a540001-686d-626c-6564-313130000002"
#define BLE_TX_CHAR_UUID      "7a540001-686d-626c-6564-313130000003"
#define BLE_STATUS_CHAR_UUID  "7a540001-686d-626c-6564-313130000004"

#define DABAO_UART_RX_PIN     2   // D2 <- Dabao PB14 (TX)
#define DABAO_UART_TX_PIN     4   // D4 -> Dabao PB13 (RX)
#define DABAO_UART_BAUD       1000000

#define BLE_MAX_CHUNK_BYTES   512
#define BLE_MAX_FRAME_BYTES   8192
#define HMBL_HEADER_LEN       14

// HMBL Opcodes (crates/protocol/src/lib.rs)
#define OP_PING                 0
#define OP_GET_VERSION          1
#define OP_GET_CAPABILITIES     2
#define OP_GET_PUBLIC_KEY       4
#define OP_SIGN                 5
#define OP_BEGIN_SIGNING_REQ    6
#define OP_GET_CHALLENGE        7
#define OP_SUBMIT_RESPONSE      8
#define OP_GET_SESSION_STATUS   9
#define OP_CANCEL_REQUEST       10
#define OP_GET_DABAO_TELEMETRY  18
#define OP_CLAIM_DEVICE_CODE    23
#define OP_GET_AUTH_POLICY      24
#define OP_UPDATE_AUTH_POLICY   25
#define OP_COMPLETE_ONBOARDING  26

// HMBL Status Codes
#define STATUS_OK               0
#define STATUS_ERROR            1

static BLECharacteristic g_rx_char;
static BLECharacteristic g_tx_char;
static BLECharacteristic g_status_char;

static volatile bool g_ble_connected = false;
static bool g_dabao_online = false;
static std::string g_bridge_status = "DEVICE_ABSENT";
static std::string g_last_dabao_pub;
static uint32_t g_last_dabao_owc = 0;

// BLE RX reassembly buffer (4-byte big-endian length prefix + HMBL frame)
static std::vector<uint8_t> g_rx_buf;
static bool g_frame_pending = false;
static std::vector<uint8_t> g_pending_frame;
static SemaphoreHandle_t g_rx_mutex = nullptr;

static void update_status_char(const std::string &new_status) {
  if (g_bridge_status != new_status) {
    g_bridge_status = new_status;
    Serial.printf("[STATUS] -> %s\n", g_bridge_status.c_str());
  }
  g_status_char.setValue((const uint8_t *)g_bridge_status.data(), g_bridge_status.size());
  if (g_ble_connected) {
    g_status_char.notify();
  }
}

// Send command to Baochip Dabao 1 byte at a time (3ms pacing) so Xous Uart2 RX IRQ never overruns
// Leading '\r' flushes any stray 0xFF line noise before the command.
static void dabao_send_paced(const std::string &cmd) {
  while (Serial2.available()) {
    Serial2.read();
  }
  Serial2.write((uint8_t)'\r');
  Serial2.flush();
  delay(15);
  std::string full = cmd + "\r";
  for (size_t i = 0; i < full.size(); i++) {
    Serial2.write((uint8_t)full[i]);
    Serial2.flush();
    delay(3);
  }
}

static bool dabao_exchange(const std::string &cmd, const char *expected_prefix, std::string &out_line, uint32_t timeout_ms = 2500) {
  dabao_send_paced(cmd);
  uint32_t start = millis();
  std::string acc;
  std::string raw_dbg;
  while (millis() - start < timeout_ms) {
    while (Serial2.available()) {
      char c = (char)Serial2.read();
      raw_dbg.push_back((c >= 0x20 && c <= 0x7e) ? c : '.');
      if (c == '\r') continue;
      if (c == '\n') {
        while (!acc.empty() && acc.back() == '\r') acc.pop_back();
        size_t pos = acc.find(expected_prefix);
        if (pos != std::string::npos) {
          out_line = acc.substr(pos);
          return true;
        }
        size_t start = acc.find_first_not_of(" \t\r");
        if (start != std::string::npos && acc.compare(start, 12, "HUMBLED_ERR:") == 0) {
          out_line = acc.substr(start);
          return false;
        }
        acc.clear();
      } else {
        acc.push_back(c);
        // Allow full hex-encoded HMBL responses up to BLE_MAX_FRAME_BYTES * 2 + prefix
        if (acc.size() > (BLE_MAX_FRAME_BYTES * 2 + 64)) {
          out_line = "HUMBLED_ERR:UART2_RX_OVERFLOW";
          return false;
        }
      }
    }
    delay(2);
  }
  if (!raw_dbg.empty()) {
    Serial.printf("[UART2 RX RAW] %s\n", raw_dbg.c_str());
  }
  return false;
}

static int g_rx_pin = DABAO_UART_RX_PIN;
static int g_tx_pin = DABAO_UART_TX_PIN;

static bool dabao_probe_info(std::string &raw_info) {
  std::string line;
  if (dabao_exchange("humbled info", "HUMBLED_INFO:", line, 1200)) {
    g_dabao_online = true;
    raw_info = line;
    size_t pub_pos = line.find("pub=");
    if (pub_pos != std::string::npos) {
      std::string rest = line.substr(pub_pos + 4);
      size_t end = rest.find(':');
      g_last_dabao_pub = (end == std::string::npos) ? rest : rest.substr(0, end);
    }
    size_t owc_pos = line.find("owc=");
    if (owc_pos != std::string::npos) {
      g_last_dabao_owc = (uint32_t)strtoul(line.c_str() + owc_pos + 4, nullptr, 10);
    }
    update_status_char("READY");
    return true;
  }

  // Fallback: try swapped RX/TX pins in case D2/D4 are crossed
  int alt_rx = (g_rx_pin == DABAO_UART_RX_PIN) ? DABAO_UART_TX_PIN : DABAO_UART_RX_PIN;
  int alt_tx = (g_tx_pin == DABAO_UART_TX_PIN) ? DABAO_UART_RX_PIN : DABAO_UART_TX_PIN;
  Serial2.end();
  Serial2.begin(DABAO_UART_BAUD, SERIAL_8N1, alt_rx, alt_tx);
  if (dabao_exchange("humbled info", "HUMBLED_INFO:", line, 1200)) {
    g_rx_pin = alt_rx;
    g_tx_pin = alt_tx;
    Serial.printf("[UART2] Auto-detected swapped pins: RX=GPIO%d, TX=GPIO%d\n", g_rx_pin, g_tx_pin);
    g_dabao_online = true;
    raw_info = line;
    size_t pub_pos = line.find("pub=");
    if (pub_pos != std::string::npos) {
      std::string rest = line.substr(pub_pos + 4);
      size_t end = rest.find(':');
      g_last_dabao_pub = (end == std::string::npos) ? rest : rest.substr(0, end);
    }
    size_t owc_pos = line.find("owc=");
    if (owc_pos != std::string::npos) {
      g_last_dabao_owc = (uint32_t)strtoul(line.c_str() + owc_pos + 4, nullptr, 10);
    }
    update_status_char("READY");
    return true;
  }
  // Restore primary pins if neither responded
  Serial2.end();
  Serial2.begin(DABAO_UART_BAUD, SERIAL_8N1, g_rx_pin, g_tx_pin);

  g_dabao_online = false;
  update_status_char("DEVICE_ABSENT");
  return false;
}

static std::string to_hex(const uint8_t *data, size_t len) {
  static const char *hex = "0123456789abcdef";
  std::string out;
  out.reserve(len * 2);
  for (size_t i = 0; i < len; i++) {
    out.push_back(hex[(data[i] >> 4) & 0xF]);
    out.push_back(hex[data[i] & 0xF]);
  }
  return out;
}

static int hex_val(char c) {
  if (c >= '0' && c <= '9') return c - '0';
  if (c >= 'a' && c <= 'f') return 10 + (c - 'a');
  if (c >= 'A' && c <= 'F') return 10 + (c - 'A');
  return -1;
}

static bool from_hex(const std::string &hex_str, std::vector<uint8_t> &out) {
  if (hex_str.size() % 2 != 0) return false;
  out.clear();
  out.reserve(hex_str.size() / 2);
  for (size_t i = 0; i < hex_str.size(); i += 2) {
    int hi = hex_val(hex_str[i]);
    int lo = hex_val(hex_str[i + 1]);
    if (hi < 0 || lo < 0) return false;
    out.push_back((uint8_t)((hi << 4) | lo));
  }
  return true;
}

static void send_ble_raw_hmbl_frame(const std::vector<uint8_t> &hmbl_frame) {
  if (!g_ble_connected) return;
  uint32_t hmbl_len = (uint32_t)hmbl_frame.size();
  if (hmbl_len < HMBL_HEADER_LEN || hmbl_len > BLE_MAX_FRAME_BYTES) return;

  std::vector<uint8_t> framed(4 + hmbl_len);
  framed[0] = (hmbl_len >> 24) & 0xFF;
  framed[1] = (hmbl_len >> 16) & 0xFF;
  framed[2] = (hmbl_len >> 8) & 0xFF;
  framed[3] = hmbl_len & 0xFF;
  memcpy(&framed[4], hmbl_frame.data(), hmbl_len);

  for (size_t off = 0; off < framed.size(); off += BLE_MAX_CHUNK_BYTES) {
    size_t chunk = framed.size() - off;
    if (chunk > BLE_MAX_CHUNK_BYTES) chunk = BLE_MAX_CHUNK_BYTES;
    g_tx_char.setValue(&framed[off], chunk);
    g_tx_char.notify();
    delay(10);
  }
}

static void send_ble_hmbl_response(uint8_t status, uint32_t req_id, const std::string &json_payload) {
  uint32_t plen = (uint32_t)json_payload.size();
  uint32_t hmbl_len = HMBL_HEADER_LEN + plen;
  if (hmbl_len > BLE_MAX_FRAME_BYTES) return;

  std::vector<uint8_t> hmbl(hmbl_len);
  hmbl[0] = 'H';
  hmbl[1] = 'M';
  hmbl[2] = 'B';
  hmbl[3] = 'L';
  hmbl[4] = 1;
  hmbl[5] = status;
  hmbl[6] = (req_id >> 24) & 0xFF;
  hmbl[7] = (req_id >> 16) & 0xFF;
  hmbl[8] = (req_id >> 8) & 0xFF;
  hmbl[9] = req_id & 0xFF;
  hmbl[10] = (plen >> 24) & 0xFF;
  hmbl[11] = (plen >> 16) & 0xFF;
  hmbl[12] = (plen >> 8) & 0xFF;
  hmbl[13] = plen & 0xFF;

  if (plen > 0) {
    memcpy(&hmbl[14], json_payload.data(), plen);
  }
  send_ble_raw_hmbl_frame(hmbl);
}

static std::string json_escape(const std::string &in) {
  std::string out;
  out.reserve(in.size() + 8);
  for (unsigned char c : in) {
    switch (c) {
      case '"':  out += "\\\""; break;
      case '\\': out += "\\\\"; break;
      case '\b': out += "\\b"; break;
      case '\f': out += "\\f"; break;
      case '\n': out += "\\n"; break;
      case '\r': out += "\\r"; break;
      case '\t': out += "\\t"; break;
      default:
        if (c < 0x20) {
          char esc[7];
          snprintf(esc, sizeof(esc), "\\u%04x", c);
          out += esc;
        } else {
          out.push_back((char)c);
        }
        break;
    }
  }
  return out;
}

static void handle_hmbl_frame(const std::vector<uint8_t> &frame) {
  if (frame.size() < HMBL_HEADER_LEN ||
      frame[0] != 'H' || frame[1] != 'M' || frame[2] != 'B' || frame[3] != 'L') {
    Serial.println("[BLE] Invalid HMBL magic/header");
    send_ble_hmbl_response(STATUS_ERROR, 0, "{\"ok\":false,\"error\":\"Invalid HMBL frame\"}");
    return;
  }

  uint8_t version = frame[4];
  uint8_t op = frame[5];
  uint32_t req_id = ((uint32_t)frame[6] << 24) | ((uint32_t)frame[7] << 16) |
                    ((uint32_t)frame[8] << 8) | (uint32_t)frame[9];
  uint32_t plen = ((uint32_t)frame[10] << 24) | ((uint32_t)frame[11] << 16) |
                  ((uint32_t)frame[12] << 8) | (uint32_t)frame[13];

  if (version != 1 || HMBL_HEADER_LEN + plen > frame.size()) {
    send_ble_hmbl_response(STATUS_ERROR, req_id, "{\"ok\":false,\"error\":\"Malformed HMBL length/version\"}");
    return;
  }

  std::string req_json((const char *)&frame[HMBL_HEADER_LEN], plen);
  Serial.printf("[BLE] HMBL op=%u req_id=%lu len=%lu\n", op, (unsigned long)req_id, (unsigned long)plen);

  if (op == OP_PING) {
    std::string info;
    bool online = dabao_probe_info(info);
    std::string resp = std::string("{\"ok\":true,\"bridge\":\"esp32-ble\",\"dabao_online\":") +
                       (online ? "true" : "false") + "}";
    send_ble_hmbl_response(STATUS_OK, req_id, resp);
  } else if (op == OP_GET_VERSION) {
    std::string resp = std::string("{\"name\":\"humbled-esp32-ble\",\"version\":\"") + HUMBLED_VERSION + "\",\"dabao_online\":" +
                       (g_dabao_online ? "true" : "false") + "}";
    send_ble_hmbl_response(STATUS_OK, req_id, resp);
  } else {
    // Transparently relay all 1P* / HMBL frames (BeginSigningRequest, ClaimDeviceCode, GetChallenge,
    // SubmitResponse, Sign, Policy, Telemetry) directly to Baochip Dabao Xous on-chip enclave.
    // Unauthenticated raw `humbled sign` is permanently removed (HMB-2026-023).
    update_status_char("BUSY");
    std::string line;
    if (!dabao_exchange("humbled hmbl_clear", "HUMBLED_OK:", line, 2000)) {
      update_status_char("DEVICE_ABSENT");
      send_ble_hmbl_response(STATUS_ERROR, req_id, "{\"ok\":false,\"error\":\"DEVICE_ABSENT: Baochip Dabao not responding on UART2\"}");
      return;
    }
    std::string hex_frame = to_hex(frame.data(), frame.size());
    for (size_t i = 0; i < hex_frame.size(); i += 64) {
      std::string chunk = hex_frame.substr(i, 64);
      if (!dabao_exchange("humbled hmbl_rx " + chunk, "HUMBLED_OK:", line, 2000)) {
        update_status_char("ERR_AUTH");
        send_ble_hmbl_response(STATUS_ERROR, req_id, "{\"ok\":false,\"error\":\"Dabao UART hmbl_rx failed\"}");
        return;
      }
    }
    if (!dabao_exchange("humbled hmbl_exec", "HUMBLED_HMBL", line, 6000)) {
      update_status_char("ERR_AUTH");
      send_ble_hmbl_response(STATUS_ERROR, req_id, "{\"ok\":false,\"error\":\"Dabao UART hmbl_exec failed\"}");
      return;
    }
    std::string resp_hex;
    if (line.rfind("HUMBLED_HMBL:", 0) == 0) {
      resp_hex = line.substr(strlen("HUMBLED_HMBL:"));
      while (!resp_hex.empty() && (resp_hex.back() == '\r' || resp_hex.back() == '\n' || resp_hex.back() == ' ')) {
        resp_hex.pop_back();
      }
    } else if (line.rfind("HUMBLED_HMBL_CHUNKED:", 0) == 0) {
      size_t total_len = (size_t)strtoul(line.c_str() + strlen("HUMBLED_HMBL_CHUNKED:"), nullptr, 10);
      resp_hex.reserve(total_len);
      while (resp_hex.size() < total_len) {
        size_t offset = resp_hex.size();
        std::string chunk_line;
        std::string tx_cmd = "humbled hmbl_tx " + std::to_string(offset);
        if (!dabao_exchange(tx_cmd, "HUMBLED_HMBL_CHUNK:", chunk_line, 3000)) {
          update_status_char("ERR_AUTH");
          send_ble_hmbl_response(STATUS_ERROR, req_id, "{\"ok\":false,\"error\":\"Dabao UART hmbl_tx failed\"}");
          return;
        }
        std::string expected = "HUMBLED_HMBL_CHUNK:" + std::to_string(offset) + ":";
        if (chunk_line.rfind(expected, 0) != 0) {
          update_status_char("ERR_AUTH");
          send_ble_hmbl_response(STATUS_ERROR, req_id, "{\"ok\":false,\"error\":\"Unexpected HMBL_CHUNK header\"}");
          return;
        }
        std::string chunk = chunk_line.substr(expected.size());
        while (!chunk.empty() && (chunk.back() == '\r' || chunk.back() == '\n' || chunk.back() == ' ')) {
          chunk.pop_back();
        }
        if (chunk.empty()) {
          update_status_char("ERR_AUTH");
          send_ble_hmbl_response(STATUS_ERROR, req_id, "{\"ok\":false,\"error\":\"Empty HMBL_CHUNK from Dabao\"}");
          return;
        }
        resp_hex += chunk;
      }
    } else {
      update_status_char("ERR_AUTH");
      send_ble_hmbl_response(STATUS_ERROR, req_id, "{\"ok\":false,\"error\":\"Unexpected HMBL exec reply from Dabao\"}");
      return;
    }
    std::vector<uint8_t> resp_frame;
    if (!from_hex(resp_hex, resp_frame)) {
      update_status_char("ERR_AUTH");
      send_ble_hmbl_response(STATUS_ERROR, req_id, "{\"ok\":false,\"error\":\"Invalid HUMBLED_HMBL hex from Dabao\"}");
      return;
    }
    update_status_char("READY");
    send_ble_raw_hmbl_frame(resp_frame);
  }
}

void setup() {
  // Prevent false brownout resets during BLE RF calibration spikes over USB cables
  WRITE_PERI_REG(RTC_CNTL_BROWN_OUT_REG, 0);
  Serial.begin(115200);
  delay(200);
  Serial.println("=================================================================");
  Serial.println("Humbled v1.1.0 ESP32 BLE GATT <-> Dabao UART2 Bridge");
  Serial.printf("UART2: RX=GPIO%d (<- PB14), TX=GPIO%d (-> PB13) @ %d baud\n",
                DABAO_UART_RX_PIN, DABAO_UART_TX_PIN, DABAO_UART_BAUD);
  Serial.println("=================================================================");

  g_rx_mutex = xSemaphoreCreateMutex();

  Serial2.setRxBufferSize(4096);
  Serial2.begin(DABAO_UART_BAUD, SERIAL_8N1, DABAO_UART_RX_PIN, DABAO_UART_TX_PIN);

  BTStatus status = BLE.begin(BLE_DEVICE_NAME);
  if (!status) {
    Serial.printf("[BLE] init failed: %s\n", status.toString());
    return;
  }
  BLE.setMTU(517);

  BLESecurity sec = BLE.getSecurity();
  sec.setIOCapability(BLEIOCapability::NoInputNoOutput);
  sec.setAuthenticationMode(true, false, true);

  BLEServer server = BLE.createServer();
  server.onConnect([](BLEServer &srv, const BLEConnInfo &conn) {
    (void)srv;
    g_ble_connected = true;
    Serial.printf("[BLE] Client connected: %s\n", conn.getAddress().toString().c_str());
  });
  server.onDisconnect([](BLEServer &srv, const BLEConnInfo &conn, uint8_t reason) {
    (void)srv;
    (void)conn;
    g_ble_connected = false;
    Serial.printf("[BLE] Client disconnected (reason=%u), restarting advertising...\n", reason);
    if (xSemaphoreTake(g_rx_mutex, portMAX_DELAY)) {
      g_rx_buf.clear();
      g_frame_pending = false;
      xSemaphoreGive(g_rx_mutex);
    }
    BLE.startAdvertising();
  });

  BLEService svc = server.createService(BLEUUID(BLE_SERVICE_UUID));

  g_rx_char = svc.createCharacteristic(
      BLEUUID(BLE_RX_CHAR_UUID),
      BLEProperty::Write | BLEProperty::WriteNR,
      BLEPermission::WriteOpen);
  g_rx_char.onWrite([](BLECharacteristic &chr, const BLEConnInfo &conn) {
    (void)conn;
    size_t len = 0;
    const uint8_t *data = chr.getValue(&len);
    if (!data || len == 0) return;

    if (xSemaphoreTake(g_rx_mutex, portMAX_DELAY)) {
      if (g_rx_buf.size() + len > BLE_MAX_FRAME_BYTES + 4) {
        g_rx_buf.clear();
        xSemaphoreGive(g_rx_mutex);
        return;
      }
      g_rx_buf.insert(g_rx_buf.end(), data, data + len);
      if (g_rx_buf.size() >= 4) {
        uint32_t expected_len = ((uint32_t)g_rx_buf[0] << 24) | ((uint32_t)g_rx_buf[1] << 16) |
                                ((uint32_t)g_rx_buf[2] << 8) | (uint32_t)g_rx_buf[3];
        if (expected_len > BLE_MAX_FRAME_BYTES) {
          g_rx_buf.clear();
        } else if (g_rx_buf.size() >= 4 + expected_len) {
          g_pending_frame.assign(g_rx_buf.begin() + 4, g_rx_buf.begin() + 4 + expected_len);
          g_rx_buf.erase(g_rx_buf.begin(), g_rx_buf.begin() + 4 + expected_len);
          g_frame_pending = true;
        }
      }
      xSemaphoreGive(g_rx_mutex);
    }
  });

  g_tx_char = svc.createCharacteristic(
      BLEUUID(BLE_TX_CHAR_UUID),
      BLEProperty::Read | BLEProperty::Notify | BLEProperty::Indicate,
      BLEPermission::ReadOpen);

  g_status_char = svc.createCharacteristic(
      BLEUUID(BLE_STATUS_CHAR_UUID),
      BLEProperty::Read | BLEProperty::Notify,
      BLEPermission::ReadOpen);
  g_status_char.setValue((const uint8_t *)g_bridge_status.data(), g_bridge_status.size());

  server.start();

  BLEAdvertising adv = BLE.getAdvertising();
  adv.addServiceUUID(BLEUUID(BLE_SERVICE_UUID));
  adv.setScanResponse(true);
  adv.start();

  Serial.printf("[BLE] Advertising '%s' with service %s\n", BLE_DEVICE_NAME, BLE_SERVICE_UUID);

  std::string info;
  if (dabao_probe_info(info)) {
    Serial.printf("[DABAO] Connected on boot: %s\n", info.c_str());
  } else {
    Serial.println("[DABAO] Not detected yet (STATUS=DEVICE_ABSENT).");
  }
}

void loop() {
  std::vector<uint8_t> frame;
  bool has_frame = false;
  if (xSemaphoreTake(g_rx_mutex, 5)) {
    if (g_frame_pending) {
      frame.swap(g_pending_frame);
      g_frame_pending = false;
      has_frame = true;
    }
    xSemaphoreGive(g_rx_mutex);
  }
  if (has_frame) {
    handle_hmbl_frame(frame);
  }

  if (Serial.available()) {
    String cmd = Serial.readStringUntil('\n');
    cmd.trim();
    if (cmd == "status") {
      Serial.printf("[DIAG] BLE=%s | DABAO=%s | STATUS=%s | OWC=%lu | PUB=%s\n",
                    g_ble_connected ? "connected" : "advertising",
                    g_dabao_online ? "online" : "absent",
                    g_bridge_status.c_str(),
                    (unsigned long)g_last_dabao_owc,
                    g_last_dabao_pub.c_str());
    } else if (cmd == "dabao info") {
      std::string info;
      if (dabao_probe_info(info)) {
        Serial.printf("[DABAO] %s\n", info.c_str());
      } else {
        Serial.println("[DABAO] Timeout / not responding on UART2");
      }
    }
  }

  static uint32_t last_probe = 0;
  if (millis() - last_probe > 5000) {
    last_probe = millis();
    std::string info;
    dabao_probe_info(info);
  }

  delay(5);
}
