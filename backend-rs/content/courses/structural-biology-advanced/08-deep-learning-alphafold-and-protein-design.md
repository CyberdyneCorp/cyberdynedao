
# Deep learning: AlphaFold and protein design

In 2020 **AlphaFold 2** largely solved the decades-old protein-structure
prediction problem, reaching near-experimental accuracy at CASP14. Its key ideas:
mine **multiple sequence alignments (MSAs)** — co-evolving residue pairs hint at
3D contacts — process them with an attention-based **Evoformer**, and a
**structure module** that outputs atomic coordinates end to end, with a
per-residue confidence score (**pLDDT**). AlphaFold (and RoseTTAFold) now provide
predicted structures for nearly every known protein, and **AlphaFold-Multimer**
tackles complexes.

The same revolution runs in reverse: **generative design**. Tools like
**RFdiffusion** denoise random coordinates into novel backbones for a desired
function, **ProteinMPNN** designs sequences that fold to a given backbone, and
diffusion/language models propose binders and enzymes never seen in nature.
Predictions still need experimental validation — for novel folds, dynamics,
ligand effects and accuracy where MSAs are shallow.

```mermaid
flowchart LR
  SEQ["Target sequence"] --> MSA["Build MSA (co-evolution)"]
  MSA --> EVO["Evoformer (attention)"]
  EVO --> SM["Structure module -> coordinates"]
  SM --> CONF["pLDDT confidence"]
  CONF --> USE["Use / validate experimentally"]
  DESIGN["Generative design: RFdiffusion + ProteinMPNN"] --> USE
```

Prediction confidence climbs with the number of effective sequences in the MSA,
then plateaus — deep alignments give high-confidence models, shallow ones do
not:

```plot
{"title": "Prediction confidence vs MSA depth", "xLabel": "effective sequences (relative)", "yLabel": "mean pLDDT (relative)", "xRange": [0, 10], "yRange": [0, 1.2], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "confidence saturates with MSA depth", "color": "#16a34a"}]}
```

**Next:** check your understanding of advanced structural biology.
