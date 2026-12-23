# Hashing & blocks

A **hash function** (Bitcoin uses SHA-256) turns any input into a fixed-size
fingerprint. Three properties make it the backbone of a blockchain:

- **deterministic** — same input always gives the same hash;
- **one-way** — you can't reverse the hash back into the input;
- **avalanche** — change one character and the hash looks completely different.

```python
import hashlib
hashlib.sha256(b"hello").hexdigest()   # 2cf24dba5fb0a30e26e83b2ac5b9e29e...
hashlib.sha256(b"hellp").hexdigest()   # 7f1a... totally different
```

## What's in a block

| Field | Purpose |
|-------|---------|
| **Previous hash** | links to the block before it |
| **Transactions** | the data being recorded (a Merkle root, really) |
| **Timestamp** | when it was made |
| **Nonce** | a number miners search for (next lesson) |

Because each block includes the **previous block's hash**, the blocks are
chained — and that makes tampering obvious:

```mermaid
flowchart LR
  B1["Block 1\nhash: 00a1"] --> B2["Block 2\nprev: 00a1\nhash: 00b2"]
  B2 --> B3["Block 3\nprev: 00b2\nhash: 00c3"]
```

If someone edits Block 1, its hash changes, so Block 2's "previous hash" no
longer matches — and every block after it breaks. To rewrite history you'd have
to redo **all** the following blocks, which (next lesson) is made deliberately
expensive.

**Next:** how the network agrees on new blocks — Proof of Work.
