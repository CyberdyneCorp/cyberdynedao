
# Molecular fingerprints

A **fingerprint** encodes a molecule as a fixed bit-vector so structures can be
compared by fast bitwise operations. Three families dominate:

- **Structural keys (MACCS)**: 166 predefined substructure questions ("is there
  an aromatic ring?", "a carboxyl?"); each bit is *interpretable*.
- **Path-based (Daylight)**: enumerate linear atom paths up to a length, hash
  each to set bits — a *hashed* fingerprint with no fixed meaning per bit.
- **Circular (ECFP / Morgan, FCFP)**: for each atom, hash its circular
  neighbourhood out to radius $r$ (ECFP4 means diameter 4, radius 2). These
  capture local environments and are the de-facto standard for similarity and
  machine learning.

```mermaid
flowchart LR
  A[Molecule] --> B[Enumerate substructures]
  B --> C[Hash to bit positions]
  C --> D["Bit-vector e.g. 2048 bits"]
  D --> E[Similarity / ML feature]
```

Hashing into a fixed length (commonly 1024 or 2048 bits) creates **bit
collisions** — different features landing on the same bit. Longer vectors and
*counted* fingerprints reduce this. The bit density rises with molecule size
but saturates as the vector fills.

```plot
{"title": "Fingerprint fill fraction vs molecule size", "xLabel": "feature count (scaled)", "yLabel": "fraction of bits set", "xRange": [0, 12], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+3)", "label": "saturating fill", "color": "#2563eb"}]}
```

ECFP fingerprints power both **similarity search** and feature input to QSAR —
the topics of the next two lessons.

**Next:** measuring how similar two fingerprints are.
