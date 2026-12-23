
# Molecular & structural figures

Macromolecular structures (PDB, and now AlphaFold predictions) are 3-D, and the
chosen **representation** answers a specific question. Tools — PyMOL, ChimeraX,
Mol* — offer a vocabulary of idioms:

- **Cartoon / ribbon** — abstracts the backbone to show secondary structure
  (helices, sheets) and overall fold.
- **Surface** — the solvent-accessible envelope, for pockets and
  complementarity.
- **Ball-and-stick / sticks** — atomic detail for active sites and ligands.

```mermaid
flowchart LR
  A[Structure question] --> B{Scale?}
  B -->|Whole fold| C[Cartoon]
  B -->|Binding pocket| D[Surface]
  B -->|Atomic mechanism| E[Sticks / ball-and-stick]
```

Colour carries meaning: by **secondary structure**, by **chain** for complexes,
by **B-factor / pLDDT** to flag mobile or low-confidence regions, or by
**electrostatic potential** on a surface (red negative, blue positive). For
AlphaFold models, always show the pLDDT confidence colouring and the PAE plot —
presenting a low-confidence loop as if it were a determined structure is a
serious error.

```plot
{"title": "AlphaFold pLDDT confidence vs residue", "xLabel": "Residue index (relative)", "yLabel": "pLDDT", "xRange": [0, 10], "yRange": [0, 100], "grid": true, "functions": [{"expr": "100/(1+exp(-(x-2)))-20*exp(-(x-7)^2)", "label": "Per-residue confidence", "color": "#2563eb"}]}
```

Finish with a scale bar or distance label, an explicit orientation, and only the
atoms the message needs — clutter is as harmful in 3-D as in 2-D.

**Next:** making figures interactive and AI-assisted.
