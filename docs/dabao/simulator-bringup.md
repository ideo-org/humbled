# Baochip BIO Simulator Bring-up Report (Phase 1)

## 1. Upstream Pinned Baseline
- **Repository:** `https://github.com/baochip/bio-sim.git`
- **Pinned Commit:** `7e9c9615e1c900c7ddae1c4645a87078b217abc3`
- **Container Image:** `ghcr.io/baochip/bio-sim:latest`

## 2. Unmodified Smoke Test Verification
The official `bio-sim` smoke test was executed inside the upstream container. The APB self-test was verified:

```json
{
    "sim": {
        "max_cycles": 1000,
        "trace": "/work/trace.fst",
        "clock_period_ns": 10
    },
    "bio": {
        "fifo_depth": 8,
        "num_gpio": 32
    },
    "test": {
        "type": "smoke",
        "name": "apb_self_test"
    }
}
```

### Execution Output
```
sfr_cfginfo @0x04 = 0x10000408 -> PASS
smoke test: apb_self_test PASS
```

- **Trace Artifact Extracted:** [tools/simulator/smoke-trace.fst](file:///N:/hack/humbled/tools/simulator/smoke-trace.fst) (45,208 bytes).

## 3. Upstream Blink Firmware Compilation & Simulation
Using the upstream `sw/Dockerfile` toolchain environment (Ubuntu 24.04 with RISC-V GNU toolchain and Zig 0.15.2):
1. Upstream firmware `sw/blink/main.c` was compiled into `sw/blink/blink.bin` (40 bytes).
2. The simulation was configured with a GPIO monitor on Pin 21:

```json
{
    "sim": {
        "max_cycles": 10000,
        "trace": "/work/blink.fst",
        "clock_period_ns": 10
    },
    "bio": {
        "fifo_depth": 8,
        "num_gpio": 32
    },
    "firmware": "/work/sw/blink/blink.bin",
    "monitors": [
        { "type": "gpio", "pin": 21 }
    ]
}
```

### Execution Output
```
gpio_out[21]: 0 -> 1 -> 0
Simulation completed: 10000 cycles
```

- **Trace Artifact Extracted:** [tools/simulator/blink-trace.fst](file:///N:/hack/humbled/tools/simulator/blink-trace.fst) (114,252 bytes).

## 4. Waveform Inspection & Reproducibility
Both waveform traces (`smoke-trace.fst` and `blink-trace.fst`) can be inspected using `gtkwave` or `surfer`. They record cycle-accurate clock, APB bus transactions, and GPIO output transitions.
The automated verification script [tools/windows/test-bio.ps1](file:///N:/hack/humbled/tools/windows/test-bio.ps1) reproduces both tests end-to-end.
