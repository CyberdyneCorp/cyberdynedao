# TLS 1.3 & forward secrecy

TLS 1.3 (2018) streamlined and hardened the protocol:

- **Faster handshake** — 1 round-trip (or 0-RTT for resumption) vs 2 before, so
  HTTPS connections set up quicker.
- **Removed legacy cruft** — no more RSA key transport, RC4, MD5, SHA-1,
  static keys; only modern AEAD ciphers (AES-GCM, ChaCha20-Poly1305).
- **Forward secrecy by default** — every session uses an **ephemeral**
  Diffie–Hellman key exchange (ECDHE). The session keys are derived from
  short-lived values and then thrown away.

**Why forward secrecy matters:** even if an attacker records your encrypted
traffic today and *later* steals the server's long-term private key, they
**still can't decrypt past sessions** — the ephemeral keys are gone. Without it,
one key compromise retroactively exposes everything ever recorded ("harvest now,
decrypt later").

Operationally: keep TLS libraries current, disable old versions (TLS ≤1.1),
prefer 1.3, use strong cipher suites, and automate certificate rotation. This is
also why **post-quantum** key exchange is being layered into TLS now — to keep
forward secrecy against future quantum attacks.
