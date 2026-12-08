#!/usr/bin/env bash
# Push the active newly generated Humbled SSH public key (no hardcoded keys)
# onto a remote test host's ~/.ssh/authorized_keys (default: point-llm / humbled-test).

set -euo pipefail

HOST="${1:-point-llm}"
REMOTE_USER="${2:-humbled-test}"

PUB_KEY=""
if command -v curl >/dev/null 2>&1; then
    PUB_KEY="$(curl --noproxy '*' -fsS http://127.0.0.1:44556/api/info 2>/dev/null | python3 -c '
import json, sys
try:
    d = json.load(sys.stdin)
    print((d.get("public_key") or {}).get("authorized_keys_line", "").strip())
except Exception:
    pass
' || true)"
fi

if [[ -z "$PUB_KEY" ]]; then
    for candidate in "$HOME/.ssh/humbled.pub" "$HOME/.humbled/keys/humbled.pub" "$HOME/.humbled/keys/default.pub"; do
        if [[ -f "$candidate" ]]; then
            PUB_KEY="$(head -n 1 "$candidate" | tr -d '\r\n')"
            break
        fi
    done
fi

if [[ -z "$PUB_KEY" || "$PUB_KEY" != ssh-ed25519* ]]; then
    echo "[ERROR] No active ssh-ed25519 public key found from 127.0.0.1:44556 or ~/.humbled/keys/." >&2
    echo "[HINT] Complete Onboarding.app or start humbled daemon first." >&2
    exit 1
fi

echo "[INFO] Authorizing live Humbled key on ${REMOTE_USER}@${HOST}:"
echo "       ${PUB_KEY}"

ssh -o BatchMode=yes "$HOST" "sudo -u '$REMOTE_USER' bash -lc '
mkdir -p ~/.ssh && chmod 700 ~/.ssh
touch ~/.ssh/authorized_keys && chmod 600 ~/.ssh/authorized_keys
if ! grep -qxF \"$PUB_KEY\" ~/.ssh/authorized_keys; then
    printf \"%s\n\" \"$PUB_KEY\" >> ~/.ssh/authorized_keys
    echo \"[OK] Added new hardware key to ~/.ssh/authorized_keys\"
else
    echo \"[OK] Hardware key already present in ~/.ssh/authorized_keys\"
fi
'"
