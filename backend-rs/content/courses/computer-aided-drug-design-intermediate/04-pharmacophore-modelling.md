
# Pharmacophore modelling

A **pharmacophore** is the abstract set of steric and electronic **features**
that a molecule must present to trigger (or block) a biological response —
independent of any specific scaffold. IUPAC features include hydrogen-bond
**donors** and **acceptors**, **hydrophobic** centres, **aromatic** rings and
positively/negatively **ionisable** groups, arranged in a defined 3D geometry.

Pharmacophores are built **structure-based** (from a ligand-protein complex) or
**ligand-based** (by aligning several known actives and extracting common
features). The model becomes a 3D query: screen a database for molecules whose
conformers can place matching features within tolerance spheres. Tools include
Phase, LigandScout and Pharmer.

```mermaid
flowchart LR
  ACT["Known active ligands"] --> ALIGN["3D alignment"]
  ALIGN --> FEAT["Extract common features"]
  FEAT --> QUERY["3D pharmacophore query"]
  QUERY --> SCREEN["Screen compound database"]
  SCREEN --> HITS["Candidate hits"]
```

Tighter feature-distance tolerances raise selectivity but shrink the number of
matching hits — a precision-recall trade-off:

```plot
{"title": "Hits retrieved vs tolerance radius", "xLabel": "feature tolerance (Angstrom)", "yLabel": "relative hits matched", "xRange": [0, 6], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "more tolerance, more hits", "color": "#16a34a"}]}
```

**Next:** quantifying activity from molecular descriptors with QSAR.
