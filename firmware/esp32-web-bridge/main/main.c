/**
 * Humbled ESP32 BLE & Web Bridge Firmware (v1.1.0 + v0.3 SPIFFS)
 * Target Hardware: ESP32-WROOM-32 (XX5R69 30-pin DevKit V1)
 *
 * Implements:
 * 1. Open-pairing BLE GATT Peripheral (NimBLE) exposing service
 *    `7a540001-686d-626c-6564-313130000001` with RX/TX/STATUS characteristics.
 * 2. Bounded HMBL frame reassembly (max chunk: 512 B, max frame: 4096 B) relayed
 *    over UART2 (TX=GPIO17, RX=GPIO16 @ 1,000,000 baud) to Baochip Dabao / Xous.
 * 3. Lightweight SPIFFS static web server + /api/esp32/diagnostics endpoint.
 */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/param.h>
#include <sys/unistd.h>
#include <sys/stat.h>

#include "esp_system.h"
#include "esp_log.h"
#include "esp_spiffs.h"
#include "esp_http_server.h"
#include "driver/uart.h"
#include "nvs_flash.h"
#include "nimble/nimble_port.h"
#include "nimble/nimble_port_freertos.h"
#include "host/ble_hs.h"
#include "services/gap/ble_svc_gap.h"
#include "services/gatt/ble_svc_gatt.h"

static const char *TAG = "humbled-esp32";

#define SPIFFS_BASE_PATH       "/spiffs"
#define BLE_MAX_CHUNK_BYTES    512
#define BLE_MAX_FRAME_BYTES    4096

/* XX5R69 30-pin DevKit V1 UART2 pins to Baochip Dabao (avoids strapping GPIO0/2/5/12) */
#define DABAO_UART_NUM         UART_NUM_2
#define DABAO_UART_TX_GPIO     17
#define DABAO_UART_RX_GPIO     16
#define DABAO_UART_BAUD        1000000

/*
 * HMB-2026-015: Open BLE pairing permitted during M0 bring-up so any central can connect.
 * Set HUMBLED_BLE_REQUIRE_BONDING to 1 before production deployment.
 */
#define HUMBLED_BLE_OPEN_PAIRING 1

/* Service UUID: 7a540001-686d-626c-6564-313130000001 (little-endian byte order) */
static const ble_uuid128_t GATT_SVC_UUID = BLE_UUID128_INIT(
    0x01, 0x00, 0x00, 0x30, 0x31, 0x31, 0x64, 0x65,
    0x6c, 0x62, 0x6d, 0x68, 0x01, 0x00, 0x54, 0x7a
);
/* RX (Write): ...0002 */
static const ble_uuid128_t GATT_RX_UUID = BLE_UUID128_INIT(
    0x02, 0x00, 0x00, 0x30, 0x31, 0x31, 0x64, 0x65,
    0x6c, 0x62, 0x6d, 0x68, 0x01, 0x00, 0x54, 0x7a
);
/* TX (Notify): ...0003 */
static const ble_uuid128_t GATT_TX_UUID = BLE_UUID128_INIT(
    0x03, 0x00, 0x00, 0x30, 0x31, 0x31, 0x64, 0x65,
    0x6c, 0x62, 0x6d, 0x68, 0x01, 0x00, 0x54, 0x7a
);
/* STATUS (Read/Notify): ...0004 */
static const ble_uuid128_t GATT_STATUS_UUID = BLE_UUID128_INIT(
    0x04, 0x00, 0x00, 0x30, 0x31, 0x31, 0x64, 0x65,
    0x6c, 0x62, 0x6d, 0x68, 0x01, 0x00, 0x54, 0x7a
);

static uint16_t s_conn_handle = BLE_HS_CONN_HANDLE_NONE;
static uint16_t s_tx_val_handle = 0;
static uint16_t s_status_val_handle = 0;
static uint8_t s_rx_buf[4 + BLE_MAX_FRAME_BYTES];
static size_t s_rx_len = 0;
static uint32_t s_rx_expected = 0;
static char s_status_str[32] = "READY";

static void init_dabao_uart(void) {
    uart_config_t uart_cfg = {
        .baud_rate = DABAO_UART_BAUD,
        .data_bits = UART_DATA_8_BITS,
        .parity = UART_PARITY_DISABLE,
        .stop_bits = UART_STOP_BITS_1,
        .flow_ctrl = UART_HW_FLOWCTRL_DISABLE,
        .source_clk = UART_SCLK_DEFAULT,
    };
    ESP_ERROR_CHECK(uart_driver_install(DABAO_UART_NUM, 4096, 4096, 0, NULL, 0));
    ESP_ERROR_CHECK(uart_param_config(DABAO_UART_NUM, &uart_cfg));
    ESP_ERROR_CHECK(uart_set_pin(
        DABAO_UART_NUM, DABAO_UART_TX_GPIO, DABAO_UART_RX_GPIO, UART_PIN_NO_CHANGE, UART_PIN_NO_CHANGE
    ));
    ESP_LOGI(TAG, "UART2 initialized for Dabao relay (TX=GPIO%d, RX=GPIO%d)", DABAO_UART_TX_GPIO, DABAO_UART_RX_GPIO);
}

static void reset_rx_state(void) {
    s_rx_len = 0;
    s_rx_expected = 0;
}

static void notify_tx_frame(const uint8_t *hmbl_resp, uint32_t resp_len) {
    if (s_conn_handle == BLE_HS_CONN_HANDLE_NONE || resp_len == 0 || resp_len > BLE_MAX_FRAME_BYTES) {
        return;
    }
    uint8_t framed[4 + BLE_MAX_FRAME_BYTES];
    framed[0] = (resp_len >> 24) & 0xff;
    framed[1] = (resp_len >> 16) & 0xff;
    framed[2] = (resp_len >> 8) & 0xff;
    framed[3] = resp_len & 0xff;
    memcpy(framed + 4, hmbl_resp, resp_len);

    size_t total = 4 + resp_len;
    for (size_t off = 0; off < total; off += BLE_MAX_CHUNK_BYTES) {
        size_t chunk_len = total - off;
        if (chunk_len > BLE_MAX_CHUNK_BYTES) chunk_len = BLE_MAX_CHUNK_BYTES;
        struct os_mbuf *om = ble_hs_mbuf_from_flat(framed + off, chunk_len);
        if (om) {
            ble_gatts_notify_custom(s_conn_handle, s_tx_val_handle, om);
        }
    }
}

static void forward_hmbl_to_dabao(const uint8_t *frame, uint32_t frame_len) {
    if (frame_len < 14 || memcmp(frame, "HMBL", 4) != 0) {
        snprintf(s_status_str, sizeof(s_status_str), "ERR_AUTH");
        return;
    }
    snprintf(s_status_str, sizeof(s_status_str), "BUSY");
    uart_flush_input(DABAO_UART_NUM);
    uart_write_bytes(DABAO_UART_NUM, (const char *)frame, frame_len);

    uint8_t resp_buf[BLE_MAX_FRAME_BYTES];
    int hdr_read = uart_read_bytes(DABAO_UART_NUM, resp_buf, 14, pdMS_TO_TICKS(10000));
    if (hdr_read < 14 || memcmp(resp_buf, "HMBL", 4) != 0) {
        snprintf(s_status_str, sizeof(s_status_str), "DEVICE_ABSENT");
        return;
    }
    uint32_t p_len = ((uint32_t)resp_buf[10] << 24) | ((uint32_t)resp_buf[11] << 16)
                   | ((uint32_t)resp_buf[12] << 8) | (uint32_t)resp_buf[13];
    if (14 + p_len > BLE_MAX_FRAME_BYTES) {
        snprintf(s_status_str, sizeof(s_status_str), "ERR_AUTH");
        return;
    }
    int body_read = 0;
    if (p_len > 0) {
        body_read = uart_read_bytes(DABAO_UART_NUM, resp_buf + 14, p_len, pdMS_TO_TICKS(5000));
    }
    if (body_read != (int)p_len) {
        snprintf(s_status_str, sizeof(s_status_str), "DEVICE_ABSENT");
        return;
    }
    snprintf(s_status_str, sizeof(s_status_str), "READY");
    notify_tx_frame(resp_buf, 14 + p_len);
}

static int gatt_rx_access_cb(uint16_t conn_handle, uint16_t attr_handle,
                             struct ble_gatt_access_ctxt *ctxt, void *arg) {
    if (ctxt->op != BLE_GATT_ACCESS_OP_WRITE_CHR) {
        return BLE_ATT_ERR_UNLIKELY;
    }
    uint16_t chunk_len = OS_MBUF_PKTLEN(ctxt->om);
    if (chunk_len == 0 || chunk_len > BLE_MAX_CHUNK_BYTES) {
        reset_rx_state();
        return BLE_ATT_ERR_INVALID_ATTR_VALUE_LEN;
    }
    if (s_rx_len + chunk_len > sizeof(s_rx_buf)) {
        reset_rx_state();
        return BLE_ATT_ERR_INVALID_ATTR_VALUE_LEN;
    }
    int rc = ble_hs_mbuf_to_flat(ctxt->om, s_rx_buf + s_rx_len, chunk_len, NULL);
    if (rc != 0) {
        reset_rx_state();
        return BLE_ATT_ERR_UNLIKELY;
    }
    s_rx_len += chunk_len;

    if (s_rx_expected == 0 && s_rx_len >= 4) {
        s_rx_expected = ((uint32_t)s_rx_buf[0] << 24) | ((uint32_t)s_rx_buf[1] << 16)
                      | ((uint32_t)s_rx_buf[2] << 8) | (uint32_t)s_rx_buf[3];
        if (s_rx_expected == 0 || s_rx_expected > BLE_MAX_FRAME_BYTES) {
            reset_rx_state();
            return BLE_ATT_ERR_INVALID_ATTR_VALUE_LEN;
        }
    }
    if (s_rx_expected > 0 && s_rx_len >= 4 + s_rx_expected) {
        uint8_t frame_copy[BLE_MAX_FRAME_BYTES];
        uint32_t flen = s_rx_expected;
        memcpy(frame_copy, s_rx_buf + 4, flen);
        reset_rx_state();
        forward_hmbl_to_dabao(frame_copy, flen);
    }
    return 0;
}

static int gatt_tx_or_status_cb(uint16_t conn_handle, uint16_t attr_handle,
                                struct ble_gatt_access_ctxt *ctxt, void *arg) {
    if (ctxt->op == BLE_GATT_ACCESS_OP_READ_CHR) {
        os_mbuf_append(ctxt->om, s_status_str, strlen(s_status_str));
        return 0;
    }
    return 0;
}

static const struct ble_gatt_svc_def gatt_svcs[] = {
    {
        .type = BLE_GATT_SVC_TYPE_PRIMARY,
        .uuid = &GATT_SVC_UUID.u,
        .characteristics = (struct ble_gatt_chr_def[]) {
            {
                .uuid = &GATT_RX_UUID.u,
                .access_cb = gatt_rx_access_cb,
                .flags = BLE_GATT_CHR_F_WRITE | BLE_GATT_CHR_F_WRITE_NO_RSP,
            },
            {
                .uuid = &GATT_TX_UUID.u,
                .access_cb = gatt_tx_or_status_cb,
                .val_handle = &s_tx_val_handle,
                .flags = BLE_GATT_CHR_F_NOTIFY | BLE_GATT_CHR_F_INDICATE,
            },
            {
                .uuid = &GATT_STATUS_UUID.u,
                .access_cb = gatt_tx_or_status_cb,
                .val_handle = &s_status_val_handle,
                .flags = BLE_GATT_CHR_F_READ | BLE_GATT_CHR_F_NOTIFY,
            },
            { 0 }
        },
    },
    { 0 }
};

static void start_ble_advertising(void);

static int ble_gap_event_cb(struct ble_gap_event *event, void *arg) {
    switch (event->type) {
    case BLE_GAP_EVENT_CONNECT:
        if (event->connect.status == 0) {
            s_conn_handle = event->connect.conn_handle;
            reset_rx_state();
            ESP_LOGI(TAG, "BLE central connected (open M0 pairing mode)");
        } else {
            start_ble_advertising();
        }
        return 0;
    case BLE_GAP_EVENT_DISCONNECT:
        s_conn_handle = BLE_HS_CONN_HANDLE_NONE;
        reset_rx_state();
        start_ble_advertising();
        return 0;
    default:
        return 0;
    }
}

static void start_ble_advertising(void) {
    struct ble_hs_adv_fields fields = {0};
    fields.flags = BLE_HS_ADV_F_DISC_GEN | BLE_HS_ADV_F_BREDR_UNSUP;
    fields.name = (uint8_t *)"Humbled-XX5R69";
    fields.name_len = strlen("Humbled-XX5R69");
    fields.name_is_complete = 1;
    fields.uuids128 = (ble_uuid128_t *)&GATT_SVC_UUID;
    fields.num_uuids128 = 1;
    fields.uuids128_is_complete = 1;
    ble_gap_adv_set_fields(&fields);

    struct ble_gap_adv_params adv_params = {0};
    adv_params.conn_mode = BLE_GAP_CONN_MODE_UND;
    adv_params.disc_mode = BLE_GAP_DISC_MODE_GEN;
    ble_gap_adv_start(BLE_OWN_ADDR_PUBLIC, NULL, BLE_HS_FOREVER, &adv_params, ble_gap_event_cb, NULL);
}

static void ble_on_sync(void) {
    start_ble_advertising();
}

static void ble_host_task(void *param) {
    nimble_port_run();
    nimble_port_freertos_deinit();
}

static void init_ble_gatt_bridge(void) {
    nimble_port_init();
    /* Open Just-Works pairing for M0 bring-up (HMB-2026-015) */
#if HUMBLED_BLE_OPEN_PAIRING
    ble_hs_cfg.sm_io_cap = BLE_SM_IO_CAP_NO_IO;
    ble_hs_cfg.sm_bonding = 1;
    ble_hs_cfg.sm_mitm = 0;
#endif
    ble_hs_cfg.sync_cb = ble_on_sync;
    ble_svc_gap_init();
    ble_svc_gatt_init();
    ble_gatts_count_cfg(gatt_svcs);
    ble_gatts_add_svcs(gatt_svcs);
    ble_svc_gap_device_name_set("Humbled-XX5R69");
    nimble_port_freertos_init(ble_host_task);
    ESP_LOGI(TAG, "NimBLE GATT service 7a540001-686d-626c-6564-313130000001 started");
}

static esp_err_t init_spiffs(void) {
    ESP_LOGI(TAG, "Initializing SPIFFS storage partition...");
    esp_vfs_spiffs_conf_t conf = {
        .base_path = SPIFFS_BASE_PATH,
        .partition_label = "storage",
        .max_files = 32,
        .format_if_mount_failed = false
    };

    esp_err_t ret = esp_vfs_spiffs_register(&conf);
    if (ret != ESP_OK) {
        ESP_LOGE(TAG, "Failed to mount SPIFFS (%s)", esp_err_to_name(ret));
        return ret;
    }

    size_t total = 0, used = 0;
    ret = esp_spiffs_info(conf.partition_label, &total, &used);
    if (ret == ESP_OK) {
        ESP_LOGI(TAG, "SPIFFS partition size: total: %d, used: %d (%d%%)", total, used, (used * 100) / total);
    }
    return ESP_OK;
}

static esp_err_t static_file_handler(httpd_req_t *req) {
    char filepath[256];
    const char *uri = req->uri;

    if (strcmp(uri, "/") == 0 || strcmp(uri, "/index.html") == 0) {
        snprintf(filepath, sizeof(filepath), "%s/index.html", SPIFFS_BASE_PATH);
    } else {
        snprintf(filepath, sizeof(filepath), "%s%s", SPIFFS_BASE_PATH, uri);
    }

    struct stat st;
    if (stat(filepath, &st) != 0) {
        if (strstr(uri, ".js") || strstr(uri, ".css") || strstr(uri, "/_app/")) {
            httpd_resp_send_404(req);
            return ESP_FAIL;
        }
        snprintf(filepath, sizeof(filepath), "%s/index.html", SPIFFS_BASE_PATH);
        if (stat(filepath, &st) != 0) {
            httpd_resp_send_404(req);
            return ESP_FAIL;
        }
    }

    FILE *fd = fopen(filepath, "r");
    if (!fd) {
        httpd_resp_send_404(req);
        return ESP_FAIL;
    }

    if (strstr(filepath, ".html")) {
        httpd_resp_set_type(req, "text/html; charset=utf-8");
        httpd_resp_set_hdr(req, "X-Frame-Options", "DENY");
    } else if (strstr(filepath, ".js")) {
        httpd_resp_set_type(req, "application/javascript");
    } else if (strstr(filepath, ".css")) {
        httpd_resp_set_type(req, "text/css");
    } else if (strstr(filepath, ".svg")) {
        httpd_resp_set_type(req, "image/svg+xml");
    } else if (strstr(filepath, ".json")) {
        httpd_resp_set_type(req, "application/json");
    }

    httpd_resp_set_hdr(req, "X-ESP32-Device", "ESP32-WROOM-32");
    httpd_resp_set_hdr(req, "X-ESP32-Board", "XX5R69-30PIN");
    httpd_resp_set_hdr(req, "X-Humbled-Client", "web2");

    char chunk[1024];
    size_t chunk_len;
    do {
        chunk_len = fread(chunk, 1, sizeof(chunk), fd);
        if (chunk_len > 0) {
            if (httpd_resp_send_chunk(req, chunk, chunk_len) != ESP_OK) {
                fclose(fd);
                return ESP_FAIL;
            }
        }
    } while (chunk_len != 0);

    fclose(fd);
    httpd_resp_send_chunk(req, NULL, 0);
    return ESP_OK;
}

static esp_err_t diagnostics_handler(httpd_req_t *req) {
    const char *resp = "{\"ok\":true,\"simulation\":{\"active\":false,\"target\":\"hardware\",\"device\":\"ESP32-WROOM-32\",\"board\":\"XX5R69-30PIN\",\"storage\":\"SPIFFS\",\"ble\":{\"active\":true,\"pairing\":\"open\",\"service_uuid\":\"7a540001-686d-626c-6564-313130000001\"}}}";
    httpd_resp_set_type(req, "application/json");
    httpd_resp_set_hdr(req, "X-ESP32-Device", "ESP32-WROOM-32");
    httpd_resp_send(req, resp, HTTPD_RESP_USE_STRLEN);
    return ESP_OK;
}

void app_main(void) {
    ESP_LOGI(TAG, "Starting Humbled ESP32-WROOM-32 (XX5R69 30-pin) BLE + Web Bridge...");
    esp_err_t ret = nvs_flash_init();
    if (ret == ESP_ERR_NVS_NO_FREE_PAGES || ret == ESP_ERR_NVS_NEW_VERSION_FOUND) {
        ESP_ERROR_CHECK(nvs_flash_erase());
        ret = nvs_flash_init();
    }
    ESP_ERROR_CHECK(ret);

    init_dabao_uart();
    init_ble_gatt_bridge();

    if (init_spiffs() != ESP_OK) {
        ESP_LOGE(TAG, "SPIFFS initialization failed!");
        return;
    }

    httpd_handle_t server = NULL;
    httpd_config_t config = HTTPD_DEFAULT_CONFIG();
    config.uri_match_fn = httpd_uri_match_wildcard;

    if (httpd_start(&server, &config) == ESP_OK) {
        httpd_uri_t diag_uri = {
            .uri = "/api/esp32/diagnostics",
            .method = HTTP_GET,
            .handler = diagnostics_handler,
            .user_ctx = NULL
        };
        httpd_register_uri_handler(server, &diag_uri);

        httpd_uri_t file_uri = {
            .uri = "/*",
            .method = HTTP_GET,
            .handler = static_file_handler,
            .user_ctx = NULL
        };
        httpd_register_uri_handler(server, &file_uri);

        ESP_LOGI(TAG, "Web bridge HTTP (port 80) + BLE GATT active");
    }
}
