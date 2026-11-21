/**
 * Humbled ESP32 Web Bridge Firmware (PRD v0.3)
 * Serves apps/web2 static client from SPIFFS flash and relays visual
 * challenge authorization requests to the authoritative Humbled microkernel.
 */

#include <stdio.h>
#include <string.h>
#include <sys/param.h>
#include <sys/unistd.h>
#include <sys/stat.h>

#include "esp_system.h"
#include "esp_log.h"
#include "esp_spiffs.h"
#include "esp_http_server.h"
#include "lwip/sockets.h"

static const char *TAG = "humbled-esp32";

#define SPIFFS_BASE_PATH   "/spiffs"
#define MAX_BUFFER_SIZE    (65536)  // 64 KB maximum payload bound
#define SIGNER_HOST        "127.0.0.1"
#define SIGNER_PORT        44555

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

    // Direct root request
    if (strcmp(uri, "/") == 0 || strcmp(uri, "/index.html") == 0) {
        snprintf(filepath, sizeof(filepath), "%s/index.html", SPIFFS_BASE_PATH);
    } else {
        snprintf(filepath, sizeof(filepath), "%s%s", SPIFFS_BASE_PATH, uri);
    }

    struct stat st;
    if (stat(filepath, &st) != 0) {
        // FR-08: missing .js/.css must return 404, never fallback to HTML
        if (strstr(uri, ".js") || strstr(uri, ".css") || strstr(uri, "/_app/")) {
            httpd_resp_send_404(req);
            return ESP_FAIL;
        }
        // SPA Fallback for client navigation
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

    // Set headers
    if (strstr(filepath, ".html")) {
        httpd_resp_set_type(req, "text/html; charset=utf-8");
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
    const char *resp = "{\"ok\":true,\"simulation\":{\"active\":false,\"target\":\"hardware\",\"device\":\"ESP32-WROOM-32\",\"storage\":\"SPIFFS\"}}";
    httpd_resp_set_type(req, "application/json");
    httpd_resp_set_hdr(req, "X-ESP32-Device", "ESP32-WROOM-32");
    httpd_resp_send(req, resp, HTTPD_RESP_USE_STRLEN);
    return ESP_OK;
}

void app_main(void) {
    ESP_LOGI(TAG, "Starting Humbled ESP32 Web Bridge Firmware...");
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

        ESP_LOGI(TAG, "Web bridge server active on port 80");
    }
}
