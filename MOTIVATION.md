# MOTIVATION.md

## Why Humbled exists

> **The laptop is the weakest link in every large breach, and your SSH key lives on it.**

### What keeps happening

**CoinDCX, July 2025: about $44M.**
Public reporting says an engineer's work laptop was compromised after a fake part-time job approach.[1]

**Binance, 29 October 2026: about $6.3B.**
Binance said the incident may involve a compromised DevOps engineer's laptop, and later said attackers used a fake job interview and software hidden in an ad to compromise the machine.\[2\]\[3\]\[4\] Binance also stated it had not found evidence of a leaked wallet private key; Humbled does not claim it would have prevented that exact attack, only that it targets the same kind of entry point.\[5\]

Different companies, different years, same entry point: **a developer's machine**.

### Why it feels personal

I'm not looking at these breaches from outside.

- I've been invited to podcasts, interviews, and code challenges that asked me to clone repos and run scripts, putting my laptop and company credentials at risk.
- My laptop was once infected through no mistake of mine. A teammate's machine was compromised and poisoned our Git repo; I ran `git pull` and didn't notice the obfuscated code.
- A friend inside CoinDCX described to me privately how the attack played out. That account stays private.

The pattern is clear: **we trust the laptop, and the laptop is where attackers go first.**

### The problem in one line

An SSH private key on disk is only as safe as everything that runs on that machine.

### The AI-era problem

Attackers can read code, find weaknesses, and move faster than a defender can follow. In a post-AI world, it is also getting harder for enterprises to investigate and prove whether an incident was an insider job or an external compromise of a developer's workstation.

### What Humbled does

- **The private key stays in the device.** It signs inside the Baochip and never appears on the host.
- **Ordinary SSH still works.** Humbled plugs in as a native OpenSSH `IdentityAgent`, so there's no wrapper binary.
- **Approval needs a person.** Signing happens only after the owner completes an authentication step.
- **Replays and rollbacks are rejected.** Monotonic counters (OWC) and single-use authorization are enforced.
- **Tamper triggers a response.** The device is built to invalidate keys when tampering is detected.

### The 1P / 1P* protocol

1P (and hardened `1P*`) is our experimental visual challenge. The goal is that a person completes an authentication step bound to the request, rather than a background script silently obtaining a signature. It is an experimental design tested against guessing and replay—not a proven claim against full host surveillance or a proof of human intent.

### What Humbled does not claim

- A compromised laptop can still **ask** for a signature. Humbled's job is to make each request require explicit owner approval and keep the private key off the host.
- It doesn't replace good hygiene, such as not running unknown repos.
- Enclave security results start in simulation (`services/signer`); physical-board validation on Baochip Dabao and the ESP32 BLE bridge is tracked in [`life/lab/`](life/lab/README.md).
- The ESP32 Bluetooth bridge is untrusted, and the Baochip remains the signing authority.

### Why Baochip

Baochip-1x is a mostly-open chip with an MMU, secure storage, and I/O cores, so the security boundary can be inspected rather than taken on faith.

### The goal

> **Make stealing a key from a developer's laptop stop being enough.**

Open source. Open hardware. Verifiable by anyone.

---

### References

1. [CoinDCX hack employee arrested ($44M crypto theft) — Cointelegraph](https://cointelegraph.com/news/coindcx-hack-employee-arrested-44m-crypto-theft)
2. [Binance cryptocurrency security hack — AP News](https://apnews.com/article/binance-cryptocurrency-security-hack-north-korea-550e9b876550f71f07098494fe735beb)
3. [Binance cryptocurrency security update — AP News](https://apnews.com/article/binance-cryptocurrency-security-39cda8ceb8095e036334a18549d3d20d)
4. [Binance says hackers used fake job interview to compromise computer before $6.3B — Reuters](https://www.reuters.com/world/binance-says-hackers-used-fake-job-interview-compromise-computer-before-63-2026-11-03/)
5. [Binance links $6.3 billion crypto theft to compromised DevOps laptop — BleepingComputer](https://www.bleepingcomputer.com/news/security/binance-links-63-billion-crypto-theft-to-compromised-devops-laptop/)
