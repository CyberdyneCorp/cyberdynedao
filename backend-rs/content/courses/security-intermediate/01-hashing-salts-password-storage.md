# Hashing, salts & password storage

**Never store passwords** — store a one-way hash, and even that needs care.

A plain `sha256(password)` is **not enough**: attackers precompute hashes of
common passwords (**rainbow tables**) and look yours up. Two fixes:

- **Salt** — a unique random value stored alongside each hash. Now identical
  passwords get different hashes, and a single rainbow table can't cover everyone.
- **Slow, memory-hard hashing** — use **bcrypt**, **scrypt**, or **Argon2**, not
  raw SHA. They're deliberately expensive (tunable work factor) so brute-forcing
  billions of guesses becomes infeasible even with GPUs.

```python
# Read-only (hashlib/bcrypt aren't in the sandbox) — the real pattern:
import bcrypt
hashed = bcrypt.hashpw(password.encode(), bcrypt.gensalt(rounds=12))
# verify later:
bcrypt.checkpw(attempt.encode(), hashed)   # constant-time compare inside
```

**HMAC** (`HMAC(key, message)`) is the keyed cousin of hashing — it proves a
message came from someone who holds the key and wasn't tampered with (message
authentication). It's what signs JWTs and API requests.

Rule of thumb: **hash + unique salt + a slow KDF (Argon2/bcrypt)**, and compare
in constant time. Never invent your own.
