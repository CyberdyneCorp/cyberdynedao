
# Identity, similarity and conservation

Once two sequences are aligned, we summarise how alike they are. **Percent
identity** is the fraction of aligned columns that hold the same residue.
**Similarity** is broader: for proteins it counts **conservative
substitutions** — swaps between chemically alike amino acids (e.g. leucine for
isoleucine) that usually preserve function — so similarity is always at least as
high as identity.

```mermaid
flowchart TB
  ALN["Aligned columns"] --> ID["Identical residue -> identity"]
  ALN --> SIM["Similar residue -> similarity"]
  ALN --> DIFF["Different -> mismatch"]
  ID --> SCORE["Summary statistics"]
  SIM --> SCORE
```

A famous rule of thumb is the **twilight zone**: above roughly 30% identity
homology is usually clear, but below it true relationships hide among chance
similarities and must be confirmed with sensitive methods. The reliability of a
percent-identity call rises steeply with the length of the aligned region,
because short matches happen by chance.

```plot
{"title": "Confidence in homology vs alignment length", "xLabel": "aligned length (residues)", "yLabel": "confidence", "xRange": [0, 100], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+20)", "label": "saturating confidence", "color": "#2563eb"}]}
```

Conservation is positional: active-site and structural residues stay fixed while
surface loops vary freely. Reading *which* columns are conserved, not just how
many, is where biological insight begins.

**Next:** seeing relatedness at a glance with dot plots.
