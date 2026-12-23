
# RDKit workflows in practice

**RDKit** is the leading open-source cheminformatics toolkit. A typical Python
workflow reads structures, sanitises them, computes fingerprints and runs an
analysis. The objects you touch most are `Mol` (a molecule) created via
`Chem.MolFromSmiles`, fingerprints from `AllChem.GetMorganFingerprintAsBitVect`,
and similarity from `DataStructs.TanimotoSimilarity`.

A standard hit-triage pipeline:

```mermaid
flowchart LR
  A["Read SDF / SMILES"] --> B[Sanitize & standardize]
  B --> C[Compute ECFP4 + descriptors]
  C --> D[Filter: Rule of Five / PAINS]
  D --> E[Similarity to known actives]
  E --> F[Cluster -> pick diverse hits]
```

Critical practical steps: **standardisation** (neutralise charges, strip salts,
canonicalise tautomers) so the same compound is never counted twice; and
**substructure filters** such as **PAINS** (Pan-Assay Interference compoundS) to
remove frequent false positives before they waste assay slots. Skipping
standardisation silently inflates duplicate and similarity counts.

Performance matters at scale: fingerprint similarity is bitwise and embarrassingly
parallel, so throughput grows nearly linearly with cores until I/O or memory
bandwidth saturates it.

```plot
{"title": "Screening throughput vs parallel workers", "xLabel": "workers", "yLabel": "relative throughput", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "saturating speed-up", "color": "#2563eb"}]}
```

**Next:** learning representations with graph neural networks.
