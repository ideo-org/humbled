idf_component_register(
    SRCS "main.c"
    INCLUDE_DIRS "."
    REQUIRES esp_http_server spiffs esp_wifi nvs_flash lwip bt driver
)

spiffs_create_partition_image(storage ../../../sim/esp32/fixtures/spiffs_root FLASH_IN_PROJECT)
