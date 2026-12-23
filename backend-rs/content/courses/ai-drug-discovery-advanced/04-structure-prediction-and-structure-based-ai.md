# Structure prediction and structure-based AI

Drug binding is 3D, so knowing the target's structure is decisive.
**AlphaFold2** and **AlphaFold3** predict protein 3D structure from sequence at
near-experimental accuracy for many proteins, collapsing what once took years of
crystallography. This unlocks **structure-based design** for targets without an
experimental structure.

Confidence is reported per residue as **pLDDT** (0–100); flexible loops and
disordered regions score low and must be treated cautiously. AI now also tackles
the harder **co-folding** problem — predicting the protein-ligand complex
directly (AlphaFold3, RoseTTAFold All-Atom).

```plot
{"title": "Model usefulness rises with structural confidence", "xLabel": "pLDDT (x10)", "yLabel": "design usefulness", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-6)))", "label": "usefulness", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  Seq[Protein sequence] --> AF[AlphaFold]
  AF --> Str[3D structure + pLDDT]
  Str --> Pocket[Pocket detection]
  Pocket --> SBD[Structure-based design / docking]
```

Predicted structures are powerful but not infallible: a high-pLDDT backbone can
still have a misplaced side chain that ruins docking. Treat predicted complexes
as hypotheses to validate.

**Next:** choosing experiments intelligently with active learning.
