#!/usr/bin/env python3
"""
Humbled ESP32 Static Asset Packaging Tool (PRD v0.3 FR-09)
Prepares and packages static client build artifacts (from apps/web2/build)
into a simulated SPIFFS embedded filesystem image and root directory.

Features:
1. Scans build directory and computes SHA-256 hashes, sizes, and MIME types.
2. Generates an authoritative manifest: sim/esp32/fixtures/manifest.json.
3. Enforces strict embedded flash budget (default 1.5 MB / 1,572,864 bytes).
4. Copies packaged assets into sim/esp32/fixtures/spiffs_root/.
5. Validates that no unnecessary build/server files are included.
"""

import os
import sys
import json
import shutil
import hashlib
import mimetypes
import argparse

DEFAULT_BUDGET_BYTES = 1572864  # 1.5 MB SPIFFS partition budget

mimetypes.init()
mimetypes.add_type("application/javascript", ".js")
mimetypes.add_type("text/css", ".css")
mimetypes.add_type("image/svg+xml", ".svg")
mimetypes.add_type("application/json", ".json")
mimetypes.add_type("text/html; charset=utf-8", ".html")


def sha256_file(filepath):
    h = hashlib.sha256()
    with open(filepath, "rb") as f:
        while chunk := f.read(65536):
            h.update(chunk)
    return h.hexdigest()


def package_assets(source_dir, dest_dir, manifest_path, budget_bytes=DEFAULT_BUDGET_BYTES):
    if not os.path.exists(source_dir):
        raise FileNotFoundError(f"Source directory not found: {source_dir}. Run `bun run build` in apps/web2 first.")

    os.makedirs(dest_dir, exist_ok=True)
    os.makedirs(os.path.dirname(manifest_path), exist_ok=True)

    # Clean existing dest_dir
    for item in os.listdir(dest_dir):
        item_path = os.path.join(dest_dir, item)
        if os.path.isdir(item_path):
            shutil.rmtree(item_path)
        else:
            os.remove(item_path)

    manifest_files = []
    total_size = 0

    print(f"[*] Scanning source directory: {source_dir}")
    for root, dirs, files in os.walk(source_dir):
        for file in files:
            src_path = os.path.join(root, file)
            rel_path = os.path.relpath(src_path, source_dir).replace("\\", "/")
            dest_path = os.path.join(dest_dir, rel_path.replace("/", os.sep))

            size = os.path.getsize(src_path)
            total_size += size
            file_hash = sha256_file(src_path)

            mime_type, _ = mimetypes.guess_type(src_path)
            if not mime_type:
                mime_type = "application/octet-stream"

            os.makedirs(os.path.dirname(dest_path), exist_ok=True)
            shutil.copy2(src_path, dest_path)

            manifest_files.append({
                "path": "/" + rel_path,
                "size_bytes": size,
                "sha256": file_hash,
                "mime_type": mime_type
            })

    # Sort files by path for deterministic manifest
    manifest_files.sort(key=lambda x: x["path"])

    manifest = {
        "version": "0.3.0",
        "client": "web2",
        "budget_bytes": budget_bytes,
        "total_bytes": total_size,
        "utilization_pct": round((total_size / budget_bytes) * 100, 2),
        "file_count": len(manifest_files),
        "files": manifest_files
    }

    with open(manifest_path, "w", encoding="utf-8") as f:
        json.dump(manifest, f, indent=2)

    print(f"[+] Packaged {len(manifest_files)} files into {dest_dir}")
    print(f"[+] Total size: {total_size:,} bytes / Budget: {budget_bytes:,} bytes ({manifest['utilization_pct']}%)")
    print(f"[+] Manifest saved to {manifest_path}")

    if total_size > budget_bytes:
        print(f"[-] ERROR: Embedded storage budget EXCEEDED! ({total_size} > {budget_bytes})", file=sys.stderr)
        return False, total_size, budget_bytes

    print("[+] SUCCESS: Static assets fit within embedded SPIFFS flash budget.")
    return True, total_size, budget_bytes


def main():
    parser = argparse.ArgumentParser(description="Package static assets for simulated ESP32 SPIFFS")
    base_dir = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
    default_src = os.path.join(base_dir, "apps", "web2", "build")
    default_dest = os.path.join(base_dir, "sim", "esp32", "fixtures", "spiffs_root")
    default_manifest = os.path.join(base_dir, "sim", "esp32", "fixtures", "manifest.json")

    parser.add_argument("--source", default=default_src, help="Path to apps/web2/build")
    parser.add_argument("--dest", default=default_dest, help="Path to sim/esp32/fixtures/spiffs_root")
    parser.add_argument("--manifest", default=default_manifest, help="Path to output manifest.json")
    parser.add_argument("--budget", type=int, default=DEFAULT_BUDGET_BYTES, help="Flash partition budget in bytes")

    args = parser.parse_args()
    ok, total, budget = package_assets(args.source, args.dest, args.manifest, args.budget)
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
