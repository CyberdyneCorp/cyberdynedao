
# AlphaFold and structure prediction

Structure-based design needs a 3D target, but many proteins lack experimental
structures. **AlphaFold2** (DeepMind, 2021) transformed the field by predicting
protein structures from sequence at near-experimental accuracy for many
proteins, using a transformer (**Evoformer**) over multiple-sequence alignments
and a structure module that outputs 3D coordinates. Its per-residue confidence
**pLDDT** and inter-domain **PAE** scores tell users where to trust the model.

For CADD this unlocks targets without crystal structures, but caveats matter:
AlphaFold predicts a single (often apo) conformation, models side chains and
binding-site flexibility imperfectly, and is **not** trained to place ligands —
so docking into predicted structures can disappoint. AlphaFold3 and successors
extend to complexes with ligands and nucleic acids, narrowing this gap.

```mermaid
flowchart LR
  SEQ["Protein sequence"] --> MSA["Build MSA + templates"]
  MSA --> EVO["Evoformer attention"]
  EVO --> STR["Structure module -> 3D coords"]
  STR --> CONF["Confidence: pLDDT / PAE"]
  CONF --> SBDD["Use in structure-based design"]
```

Docking and design reliability tracks model confidence — high-pLDDT pockets give
usable structures, low-confidence regions do not:

```plot
{"title": "Docking reliability vs model confidence", "xLabel": "binding-site pLDDT", "yLabel": "relative docking reliability", "xRange": [0, 100], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-70)/8))", "label": "usable above ~70 pLDDT", "color": "#2563eb"}]}
```

**Next:** balancing many objectives in lead optimisation.
