
# Homology and comparative modeling

When no experimental structure exists, **homology (comparative) modeling** builds
one from a related protein of known structure. It rests on a key fact: **structure
is more conserved than sequence**, so homologous proteins share a fold.

The classic pipeline: (1) **template search** — find structures of homologs (e.g.
via BLAST/HHblits against the PDB); (2) **target–template alignment** — a careful
sequence alignment, the step that most determines model quality; (3) **model
building** — copy conserved core coordinates and build the rest, as **MODELLER** does
by satisfying spatial restraints; (4) **loop and side-chain modeling**; (5)
**refinement and validation**. Accuracy tracks **sequence identity**: above $\sim 50\%$
models rival medium-resolution experiments, around $30\%$ they are useful with care,
and below the **twilight zone** ($\sim 20$–$25\%$) alignments become unreliable.

```mermaid
flowchart LR
  TARGET["Target sequence"] --> SEARCH["Template search (PDB homologs)"]
  SEARCH --> ALIGN["Target-template alignment"]
  ALIGN --> BUILD["Build core (MODELLER restraints)"]
  BUILD --> LOOP["Model loops + side chains"]
  LOOP --> VAL["Refine + validate"]
```

Model quality degrades sharply as identity drops. A stylised curve shows accuracy
falling off as percent identity decreases toward the twilight zone:

```plot
{"title": "Model accuracy vs sequence identity (stylised)", "xLabel": "sequence identity (scaled)", "yLabel": "relative model accuracy", "xRange": [0, 10], "yRange": [0, 1.2], "grid": true, "functions": [{"expr": "1/(1+(3/x)^2)", "label": "accuracy rising with identity (Hill)", "color": "#2563eb"}]}
```

**Next:** how deep learning rewrote the structure-prediction game.
