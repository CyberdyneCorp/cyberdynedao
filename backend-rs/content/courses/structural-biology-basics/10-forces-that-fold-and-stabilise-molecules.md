
# Forces that fold and stabilise molecules

No covalent bond decides a protein's fold; it emerges from many **weak,
noncovalent interactions** acting together. The dominant driver is the
**hydrophobic effect**: water orders around nonpolar side chains, and the system
gains entropy by burying them in a core, so folding is largely entropy-driven.
Layered on top are **hydrogen bonds** (backbone and side chain), **van der Waals
contacts** from tight atomic packing, and **electrostatic salt bridges** between
oppositely charged groups.

These forces nearly cancel: the unfolded state has huge conformational entropy
that opposes folding. A typical small protein is stable by only **20–60 kJ/mol** —
the difference between two large numbers — which is why proteins are *marginally*
stable and can be unfolded by heat, pH or denaturants such as urea.

```mermaid
flowchart TB
  HYD["Hydrophobic effect (entropy-driven, dominant)"] --> NET["Net folding free energy"]
  HB["Hydrogen bonds"] --> NET
  VDW["Van der Waals packing"] --> NET
  ES["Salt bridges / electrostatics"] --> NET
  ENT["Backbone conformational entropy (opposes)"] --> NET
  NET --> FOLD["Marginally stable folded state"]
```

The buried nonpolar surface area scales the stabilising free energy almost
linearly — a key rule used in protein design:

```plot
{"title": "Stabilising free energy vs buried nonpolar area", "xLabel": "buried area (nm^2)", "yLabel": "|ΔG| gained (kJ/mol)", "xRange": [0, 6], "yRange": [0, 30], "grid": true, "functions": [{"expr": "4.5*x", "label": "ΔG ≈ 4.5·area", "color": "#16a34a"}]}
```

**Next:** check your understanding of structural fundamentals.
