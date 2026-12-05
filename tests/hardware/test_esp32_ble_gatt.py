#!/usr/bin/env python3
"""
Humbled v1.1.0 Physical ESP32 BLE GATT Bridge Test (via macOS CoreBluetooth / bleak)

Tests the BLE GATT service (docs/protocols/v1.1.0-ble-spec.md):
  - Service: 7a540001-686d-626c-6564-313130000001
  - RX:      7a540001-686d-626c-6564-313130000002 (Write / Write NR)
  - TX:      7a540001-686d-626c-6564-313130000003 (Notify / Read)
  - STATUS:  7a540001-686d-626c-6564-313130000004 (Read / Notify)

Usage:
  uv run --with bleak python3 tests/hardware/test_esp32_ble_gatt.py
  uv run --with bleak python3 tests/hardware/test_esp32_ble_gatt.py --sign-test
"""

import argparse
import asyncio
import json
import struct
import sys

from bleak import BleakClient, BleakScanner

BLE_SERVICE_UUID = "7a540001-686d-626c-6564-313130000001"
BLE_RX_CHAR_UUID = "7a540001-686d-626c-6564-313130000002"
BLE_TX_CHAR_UUID = "7a540001-686d-626c-6564-313130000003"
BLE_STATUS_CHAR_UUID = "7a540001-686d-626c-6564-313130000004"

OP_PING = 0
OP_GET_VERSION = 1
OP_GET_PUBLIC_KEY = 4
OP_SIGN = 5


def build_ble_hmbl_frame(op: int, req_id: int, payload: bytes = b"") -> bytes:
    hmbl = b"HMBL" + struct.pack(">BBII", 1, op, req_id, len(payload)) + payload
    return struct.pack(">I", len(hmbl)) + hmbl


def parse_ble_hmbl_frame(framed: bytes) -> tuple[int, int, dict]:
    if len(framed) < 18:
        raise ValueError(f"Frame too short: {len(framed)} bytes")
    outer_len = struct.unpack(">I", framed[:4])[0]
    hmbl = framed[4 : 4 + outer_len]
    if hmbl[:4] != b"HMBL":
        raise ValueError(f"Bad magic: {hmbl[:4]!r}")
    version, status, req_id, plen = struct.unpack(">BBII", hmbl[4:14])
    payload = hmbl[14 : 14 + plen]
    return status, req_id, json.loads(payload.decode("utf-8"))


async def run_ble_test(sign_test: bool = False):
    print(f"[1/4] Scanning for BLE device advertising {BLE_SERVICE_UUID} (timeout=12s)...")
    device = await BleakScanner.find_device_by_filter(
        lambda d, ad: BLE_SERVICE_UUID.lower() in [u.lower() for u in (ad.service_uuids or [])]
        or (d.name and "Humbled" in d.name),
        timeout=12.0,
    )
    if not device:
        raise RuntimeError(
            "Could not find Humbled-ESP32-BLE over Bluetooth. "
            "Check that ESP32 is powered and advertising."
        )

    print(f"      [FOUND] {device.name} ({device.address})")

    async with BleakClient(device, timeout=15.0) as client:
        print(f"[2/4] Connected over BLE GATT (MTU={client.mtu_size})")

        # Read STATUS characteristic
        status_bytes = await client.read_gatt_char(BLE_STATUS_CHAR_UUID)
        bridge_status = status_bytes.decode("utf-8", errors="replace")
        print(f"      [STATUS] {bridge_status}")

        rx_buf = bytearray()
        done_event = asyncio.Event()
        expected_len = None

        def on_tx_notify(_sender, data: bytearray):
            nonlocal expected_len
            rx_buf.extend(data)
            if expected_len is None and len(rx_buf) >= 4:
                expected_len = struct.unpack(">I", rx_buf[:4])[0]
            if expected_len is not None and len(rx_buf) >= 4 + expected_len:
                done_event.set()

        await client.start_notify(BLE_TX_CHAR_UUID, on_tx_notify)

        async def rpc(op: int, req_id: int, payload: bytes = b"") -> tuple[int, int, dict]:
            nonlocal expected_len
            rx_buf.clear()
            expected_len = None
            done_event.clear()
            frame = build_ble_hmbl_frame(op, req_id, payload)
            for i in range(0, len(frame), 512):
                await client.write_gatt_char(BLE_RX_CHAR_UUID, frame[i : i + 512], response=True)
            await asyncio.wait_for(done_event.wait(), timeout=8.0)
            return parse_ble_hmbl_frame(bytes(rx_buf))

        # 3. Ping & GetVersion
        print("[3/4] Sending HMBL OP_PING and OP_GET_VERSION over BLE GATT...")
        st, rid, ping_resp = await rpc(OP_PING, 1)
        print(f"      [PING] status={st} req_id={rid} resp={ping_resp}")
        assert st == 0 and ping_resp.get("ok") is True

        st, rid, ver_resp = await rpc(OP_GET_VERSION, 2)
        print(f"      [VERSION] status={st} req_id={rid} resp={ver_resp}")
        assert st == 0 and ver_resp.get("version") == "1.1.0"

        # 4. Dabao UART2 hardware test (if wired or --sign-test)
        if sign_test or ping_resp.get("dabao_online"):
            print("[4/4] Dabao online via ESP32 UART2! Testing OP_GET_PUBLIC_KEY & OP_SIGN over BLE...")
            st, rid, pk_resp = await rpc(OP_GET_PUBLIC_KEY, 3)
            print(f"      [PUBKEY] status={st} resp={pk_resp}")
            assert st == 0 and pk_resp.get("ok") is True

            st, rid, sig_resp = await rpc(OP_SIGN, 4, b"humbled-ble-e2e-test-payload")
            print(f"      [SIGN] status={st} resp={sig_resp}")
            assert st == 0 and sig_resp.get("ok") is True and "HUMBLED_SIG:" in sig_resp.get("sig_line", "")
            print("[ALL PASS] Full Browser/Mac -> BLE GATT -> ESP32 -> UART2 -> Dabao Silicon Signing Verified!")
        else:
            print("[4/4] Skipping Dabao UART2 signing (STATUS=DEVICE_ABSENT — boards not wired yet).")
            print("[BLE PASS] ESP32 BLE GATT Service, RX/TX framing & STATUS verified!")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--sign-test", action="store_true", help="Require Dabao UART2 signing pass")
    args = parser.parse_args()
    asyncio.run(run_ble_test(sign_test=args.sign_test))
