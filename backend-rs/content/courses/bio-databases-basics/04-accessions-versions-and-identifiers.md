
# Accessions, versions and identifiers

Every record carries a stable **accession** — a database-issued identifier that
must never be reused for a different entity. Their shapes encode their source:
a GenBank nucleotide looks like `M10051`, a RefSeq transcript like `NM_000518`,
a RefSeq protein like `NP_000509`, a UniProt accession like `P68871`, and a PDB
entry is a short code such as `4HHB`. Learning to read these prefixes tells you
instantly which database and molecule type you are dealing with.

Records change as knowledge improves, so accessions carry a **version** suffix:
`NM_000518.5` is the fifth revision of that transcript. Cite the versioned form
for reproducibility — the bare accession always resolves to the latest version,
which may differ from what your analysis used.

```mermaid
flowchart TB
  ACC["Accession NM_000518"] --> V1["NM_000518.4 (older)"]
  ACC --> V2["NM_000518.5 (current)"]
  V2 --> CITE["Cite versioned ID for reproducibility"]
```

Distinct from accessions are internal **GI numbers** (legacy NCBI integers) and
**secondary accessions** left behind when records merge. A single biological
molecule — say human haemoglobin beta — therefore appears under many IDs across
databases (Gene `3043`, RefSeq `NM_000518`, UniProt `P68871`, PDB `4HHB`).
Reconciling these is the **identifier mapping** problem, central to data
integration.

**Next:** how FASTA and GenBank flat files actually store sequences.
