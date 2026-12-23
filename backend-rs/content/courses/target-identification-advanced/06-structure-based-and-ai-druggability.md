
# Structure-based and AI druggability

**AlphaFold2/3** and successors made high-quality predicted structures available
for nearly the whole proteome, vastly expanding structure-based target
assessment beyond the experimentally solved fraction. With a model in hand we can
detect cryptic pockets, run **molecular docking** and estimate ligandability for
targets that previously had no structure.

Deep learning now also drives druggability and discovery directly: **DiffDock**
and related diffusion models predict ligand poses; co-folding methods predict the
protein–ligand complex; and structure-conditioned **generative models** design
novel binders. These let us ask not just "is there a pocket?" but "can a molecule
plausibly fill it?".

```mermaid
flowchart LR
  SEQ["Protein sequence"] --> AF["AlphaFold structure"]
  AF --> POCK["Pocket / cryptic-site detection"]
  POCK --> DOCK["Docking / co-folding (DiffDock)"]
  DOCK --> SCORE["Ligandability & pose confidence"]
  SCORE --> GEN["Generative binder design"]
```

A caveat: predicted models carry **confidence** (pLDDT, PAE). Low-confidence and
intrinsically disordered regions mislead pocket detection, so model reliability
gates downstream use. Usable structure-derived signal rises steeply with model
confidence and then plateaus — high-pLDDT cores are trustworthy, the long tail of
low-confidence residues is not.

```plot
{"title": "Usable structural signal vs model confidence (pLDDT)", "xLabel": "predicted confidence pLDDT (scaled)", "yLabel": "reliable structural signal", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "reliability", "color": "#2563eb"}]}
```

**Next:** targeting the undruggable with new modalities.
