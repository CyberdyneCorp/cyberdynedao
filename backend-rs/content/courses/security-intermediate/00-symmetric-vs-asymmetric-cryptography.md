# Symmetric vs asymmetric cryptography

Two families, used together in practice.

**Symmetric** — one shared secret key encrypts and decrypts (AES is the
standard). Fast, great for bulk data. The hard part is **getting the key to the
other party** without anyone intercepting it.

**Asymmetric (public-key)** — a **key pair**: a *public* key anyone can have, and
a *private* key you guard. What one encrypts, only the other decrypts (RSA,
elliptic-curve). Slow, but it solves key distribution: publish your public key
freely.

**The hybrid everyone uses** (e.g. TLS): asymmetric crypto to agree on a fresh
symmetric **session key**, then fast symmetric crypto for the actual data. Best
of both.

Security scales with **key length**, exponentially — adding bits multiplies the
attacker's work:

```plot
{"title": "Attacker effort doubles per key bit", "xLabel": "extra key bits", "yLabel": "relative work", "xRange": [0, 16], "yRange": [0, 70000], "functions": [{"expr": "2^x", "label": "work = 2^bits", "color": "#dc2626"}]}
```

Symmetric and asymmetric key sizes aren't comparable bit-for-bit: AES-128 is
roughly as strong as RSA-3072, because attacks on each scale differently.
