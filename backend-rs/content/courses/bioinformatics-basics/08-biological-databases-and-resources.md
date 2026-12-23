
# Biological databases and resources

A defining feature of bioinformatics is its reliance on **public databases**.
Most analyses begin or end with a lookup against a curated resource maintained
by international centres (NCBI, EMBL-EBI, DDBJ).

Key resources include:

- **GenBank / ENA / DDBJ** — the primary nucleotide sequence archives (mirrored).
- **RefSeq** — curated, non-redundant reference sequences.
- **UniProt** — protein sequences with functional annotation.
- **PDB** — experimentally determined 3D protein structures.
- **Ensembl / UCSC Genome Browser** — annotated genomes with visualisation.
- **SRA** — raw sequencing reads from experiments.

```mermaid
flowchart TB
  EXP["Experiment"] --> SRA["SRA: raw reads"]
  SRA --> GB["GenBank/ENA: assembled sequences"]
  GB --> REFSEQ["RefSeq: curated references"]
  GB --> UNIPROT["UniProt: proteins"]
  UNIPROT --> PDB["PDB: structures"]
```

Databases grow roughly exponentially as sequencing scales, so search and
indexing must keep pace. Identifiers (accession numbers) and cross-references
let tools navigate between resources programmatically via APIs.

```plot
{"title": "Database entry growth over time", "xLabel": "years", "yLabel": "relative number of entries", "xRange": [0, 15], "yRange": [0, 25], "grid": true, "functions": [{"expr": "exp(0.22*x)", "label": "entries", "color": "#dc2626"}]}
```

**Next:** test your grasp of the fundamentals.
