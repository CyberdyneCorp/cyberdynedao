# Encoding vs encryption vs hashing

Three things that look similar and are constantly mixed up:

| | Reversible? | Needs a key? | Purpose |
|---|---|---|---|
| **Encoding** (Base64, URL) | yes, by anyone | no | safe transport of bytes |
| **Encryption** | yes, *with the key* | yes | confidentiality |
| **Hashing** (SHA-256) | **no** | no | integrity, fingerprints |

**Base64 is not security** — it's just bytes-to-text. Anyone can decode it.

**Hashing** is one-way: easy to compute, infeasible to invert, and a tiny input
change flips ~half the output bits (the *avalanche* effect). It's how we store
passwords (as salted hashes, never plaintext) and verify file integrity.

Why brute force fails against a good key: the **keyspace** doubles with every
bit. At $2^{128}$ keys, even a billion-guesses-per-second machine would take far
longer than the age of the universe:

```plot
{"title": "Keyspace = 2^bits grows exponentially", "xLabel": "key length (bits)", "yLabel": "possible keys", "xRange": [0, 20], "yRange": [0, 1100000], "functions": [{"expr": "2^x", "label": "2^bits", "color": "#dc2626"}]}
```

That's why "long random key" beats "clever secret algorithm" — security rests on
the **key**, not on hiding the method (Kerckhoffs's principle).
