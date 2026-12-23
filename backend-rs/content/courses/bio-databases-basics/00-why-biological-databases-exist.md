
# Why biological databases exist

Sequencing a genome or solving a protein structure is only useful if others can
find, reuse and build on the result. Since the 1980s the community has pooled
this output into **public databases** so that a sequence deposited in Tokyo can
be queried minutes later in São Paulo. The growth is staggering: the
**International Nucleotide Sequence Database Collaboration** (INSDC) — GenBank
(NCBI, USA), the ENA (EMBL-EBI, Europe) and the DDBJ (Japan) — mirrors the same
records daily, and the volume has grown roughly **exponentially** for decades,
doubling every ~18 months in the high-throughput era.

Databases fall into two broad types. **Primary (archival)** databases store
author-submitted experimental data as-is (GenBank, the PDB). **Secondary
(curated)** databases add expert annotation, non-redundancy and cross-links
(UniProt/Swiss-Prot, RefSeq, Pfam). Most discovery work touches both.

```mermaid
flowchart LR
  LAB["Sequencing / structure lab"] --> SUB["Submit record"]
  SUB --> INSDC["INSDC: GenBank / ENA / DDBJ"]
  INSDC --> CUR["Curated: UniProt, RefSeq, Pfam"]
  CUR --> USER["Researcher queries & reuses"]
```

The exponential accumulation of records is what forces us to treat data
*management* — not just storage — as a discipline:

```plot
{"title": "Growth of public sequence records", "xLabel": "years since 1990", "yLabel": "records (relative)", "xRange": [0, 20], "yRange": [0, 30], "grid": true, "functions": [{"expr": "exp(0.18*x)", "label": "exponential growth", "color": "#2563eb"}]}
```

**Next:** the three pillars — NCBI, UniProt and the PDB.
