
# Canonicalisation and structure validation

Because SMILES is non-unique, comparing molecules by raw string fails — `CCO`
and `OCC` are the same ethanol. **Canonicalisation** fixes a deterministic atom
ordering so every input for a molecule yields one **canonical SMILES**. The
classic approach is the **Morgan algorithm**: assign each atom an initial
invariant (degree, element, charge), then iteratively refine by summing
neighbours' values until ranks stabilise, breaking ties consistently. Modern
toolkits (RDKit, OpenEye) use refined variants of this idea.

A second normaliser is **InChI** (IUPAC International Chemical Identifier), a
layered canonical string designed as a registry standard; its hash, the
**InChIKey**, gives a fixed-length searchable key for exact-structure lookup.

```mermaid
flowchart LR
  A[Input SMILES] --> B[Sanitise: valence, aromaticity]
  B --> C[Canonical atom ranking]
  C --> D[Canonical SMILES]
  B --> E[InChI / InChIKey]
```

**Sanitisation** runs first: it checks valences, perceives **aromaticity**
(does a ring satisfy Hückel's $4n+2$ rule?), kekulises, and computes implicit
hydrogens. Invalid structures are flagged so bad data never enters the
pipeline. Canonicalisation is what makes deduplication of a million-compound
library tractable: hash the canonical form and group identical hashes — the
collision count falls toward zero as the representation becomes truly unique.

```plot
{"title": "Duplicate collisions vs canonicalisation quality", "xLabel": "normalisation effort", "yLabel": "false duplicates", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "residual errors", "color": "#dc2626"}]}
```

**Next:** the file formats and databases that store all this.
