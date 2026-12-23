
# Structure prediction with AlphaFold

**AlphaFold2** solved a 50-year grand challenge: predicting a protein's 3D fold
from its sequence at near-experimental accuracy. It combines a **multiple
sequence alignment** (capturing evolutionary co-variation that signals contacts)
with the **Evoformer**, a transformer that jointly reasons over the MSA and a
pairwise residue representation, then a **structure module** that outputs 3D
coordinates end to end.

```mermaid
flowchart LR
  SEQ["Query sequence"] --> MSA["MSA + templates"]
  MSA --> EVO["Evoformer (attention over MSA & pairs)"]
  EVO --> STRUCT["Structure module -> 3D coords"]
  STRUCT --> PLDDT["Per-residue confidence (pLDDT)"]
```

AlphaFold reports a per-residue confidence, **pLDDT** (0–100); high values mark
well-determined regions, low values often flag intrinsic disorder. The AlphaFold
DB released predicted structures for nearly all known proteins, transforming
structural biology. **AlphaFold-Multimer** and **AlphaFold3** extend this to
complexes and to ligands, nucleic acids and modified residues.

Prediction accuracy climbs steeply with the depth of the evolutionary alignment,
then saturates — more homologues help, up to a point:

```plot
{"title": "Accuracy vs MSA depth", "xLabel": "number of homologues (log)", "yLabel": "structure accuracy", "xRange": [0,10], "yRange": [0,1], "grid": true, "functions": [{"expr": "x/(x+2)", "label": "accuracy", "color": "#16a34a"}]}
```

**Next:** generative models for molecular design.
