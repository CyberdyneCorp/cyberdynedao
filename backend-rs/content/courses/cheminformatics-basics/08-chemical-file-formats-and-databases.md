
# Chemical file formats and databases

Chemical structures travel between tools in standard formats. The **MDL
Molfile** (`.mol`) is a connection table listing atom coordinates and a bond
block; the **SDF** (`.sdf`) concatenates many Molfiles plus tagged property
fields, making it the standard for shipping screening libraries with data.
**SMILES** files (`.smi`) are lightweight one-line-per-molecule tables, while
**PDB** and **mol2** carry 3D coordinates for docking and modelling.

```mermaid
flowchart LR
  A[Drawing tool] --> B[".mol / .sdf"]
  B --> C[Toolkit RDKit]
  C --> D[".smi canonical"]
  D --> E[(Database)]
  E --> F[Search & retrieval]
```

Public databases anchor the field. **PubChem** (NIH) holds over 100 million
compounds with bioassay data; **ChEMBL** (EMBL-EBI) curates ~2 million
bioactive molecules with measured potencies; the **PDB** stores macromolecular
structures; **DrugBank** and **ZINC** serve drug and purchasable-compound data.
Each entry is keyed by an identifier (PubChem CID, ChEMBL ID, InChIKey) so
records can be cross-referenced.

The practical lesson: always convert incoming structures to a **canonical**
form on ingest, store the InChIKey for exact lookup, and keep a fingerprint
column for similarity — the size of these collections grows steeply year on
year.

```plot
{"title": "Public compound counts over time", "xLabel": "years", "yLabel": "relative size", "xRange": [0, 12], "yRange": [0, 30], "grid": true, "functions": [{"expr": "exp(0.3*x)", "label": "database growth", "color": "#16a34a"}]}
```

**Next:** a knowledge check on representation fundamentals.
