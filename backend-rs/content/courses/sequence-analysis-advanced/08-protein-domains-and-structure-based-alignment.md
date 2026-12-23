
# Protein domains and structure-based alignment

Proteins are modular: a **domain** is an independently folding, evolutionarily
reusable unit, and most proteins are mosaics of several. Classifying domains is
how we transfer functional annotation across the proteome. **Pfam** stores
profile-HMM models of domain families; **InterPro** integrates Pfam, PROSITE,
SMART and others; **CATH** and **SCOP** classify domains by 3D structure.

```mermaid
flowchart LR
  SEQ["Query protein"] --> SCAN["Scan against Pfam HMMs"]
  SCAN --> DOM["Identified domains"]
  DOM --> INT["InterPro integration"]
  INT --> ANN["Functional annotation (GO terms)"]
```

Structure is conserved far longer than sequence, so two proteins can share a fold
at undetectable sequence identity. **Structure-based alignment** (DALI, TM-align)
superposes 3D coordinates rather than residues, and the **TM-score** measures
similarity on a 0–1 scale where above ~0.5 implies the same fold. As sequences
diverge, sequence identity collapses while structural similarity persists.

```plot
{"title": "Structure outlasts sequence as divergence grows", "xLabel": "evolutionary divergence", "yLabel": "similarity (0-1)", "xRange": [0, 8], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "sequence identity", "color": "#dc2626"}, {"expr": "exp(-0.12*x)", "label": "structural similarity", "color": "#16a34a"}]}
```

This is why domain and fold recognition extend homology detection well beyond the
reach of raw sequence alignment.

**Next:** protein language models and AlphaFold.
