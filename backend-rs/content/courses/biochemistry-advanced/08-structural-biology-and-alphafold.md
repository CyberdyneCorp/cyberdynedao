
# Structural biology and AlphaFold

Function follows structure, so determining structures is central. The classical
experimental methods are **X-ray crystallography** (diffraction from a crystal,
historically dominant), **nuclear magnetic resonance (NMR)** for smaller
proteins in solution, and **cryo-electron microscopy (cryo-EM)**, whose
resolution revolution now resolves large complexes near-atomically without
crystals.

The long-standing **protein-folding problem** — predicting 3D structure from
sequence alone — was largely solved computationally by **AlphaFold2** (DeepMind,
2021). It is a deep neural network that reads a multiple-sequence alignment,
infers residue co-evolution (correlated mutations imply spatial contact), and a
transformer-based **Evoformer** plus a structure module outputs atomic
coordinates with a per-residue confidence score (**pLDDT**). It reached
experimental accuracy at CASP14 and now covers essentially every known protein
sequence.

```mermaid
flowchart LR
  SEQ["Amino-acid sequence"] --> MSA["Multiple-sequence alignment"]
  MSA --> EVO["Evoformer (co-evolution attention)"]
  EVO --> SM["Structure module"]
  SM --> STR["3D coordinates + pLDDT confidence"]
  STR --> USE["Function, docking, design"]
```

Prediction confidence rises with the depth of the alignment — more homologous
sequences give a richer co-evolution signal, with diminishing returns:

```plot
{"title": "Prediction confidence vs alignment depth", "xLabel": "homologous sequences (log)", "yLabel": "mean pLDDT (a.u.)", "xRange": [0, 12], "yRange": [0, 100], "grid": true, "functions": [{"expr": "95*x/(2+x)", "label": "saturating confidence", "color": "#16a34a"}]}
```

Newer tools (AlphaFold3, RoseTTAFold) extend prediction to complexes and
ligands, and generative models (RFdiffusion, ProteinMPNN) now **design** novel
proteins.

**Next:** simulating and modelling metabolism dynamically.
