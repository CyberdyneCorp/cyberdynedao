
# Data management & licensing

Code is only half of a result — the **data** must be findable, intact and
legally reusable. Three habits matter.

**Integrity by checksum.** A cryptographic hash detects silent corruption: if
even one byte changes, the digest changes completely.

```bash
sha256sum data/raw/measurements.csv > data/raw/measurements.csv.sha256
sha256sum -c data/raw/measurements.csv.sha256   # verify later
```

**A persistent identifier.** Deposit datasets in an archive (Zenodo, Dryad,
Figshare) that mints a **DOI** — a stable citation that won't rot like a URL.

```mermaid
flowchart LR
  C[Collect data] --> V[Validate + checksum]
  V --> A[Archive: Zenodo/Dryad]
  A --> DOI[Mint DOI]
  DOI --> Cite[Cite in paper]
```

**A licence.** Without one, code and data are "all rights reserved" and nobody
may legally reuse them. Use a recognised licence: **MIT/BSD/Apache-2.0** for
code, **CC0 or CC BY** for data. A `LICENSE` file in the repo makes the terms
machine-readable and unambiguous.

Together, version control + pinned environment + archived, licensed data form
the reproducible package that a reader needs.

**Next:** test what you've learned.
