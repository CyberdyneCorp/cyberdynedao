
# Searching and retrieving records

Two retrieval modes dominate. **Text/field search** finds records by metadata:
NCBI's **Entrez** lets you combine terms with Boolean operators and field tags,
e.g. `hemoglobin[Title] AND Homo sapiens[Organism] AND refseq[Filter]`. UniProt
and the PDB offer analogous structured query builders. The skill is narrowing a
huge hit list with the right fields rather than free-text alone.

**Sequence-similarity search** finds records by content. **BLAST** (Basic Local
Alignment Search Tool) takes a query sequence and ranks database hits by local
alignment score, reporting an **E-value** — the number of hits this good
expected by chance. Smaller E-values mean more significant matches; the E-value
falls roughly exponentially as alignment score rises.

```plot
{"title": "BLAST significance vs alignment score", "xLabel": "bit score", "yLabel": "E-value", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "E-value decays with score", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  Q["Query"] --> T{"Know an ID or keyword?"}
  T -->|yes| ENT["Entrez / field search"]
  T -->|no, have a sequence| BL["BLAST similarity search"]
  ENT --> R["Records"]
  BL --> R
```

Both modes return accessions you can then fetch in FASTA, GenBank or other
formats — the bridge from *finding* data to *using* it.

**Next:** turning ad-hoc retrieval into reproducible workflows.
