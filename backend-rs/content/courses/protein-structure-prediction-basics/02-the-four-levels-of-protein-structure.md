
# The four levels of protein structure

Protein architecture is described at four levels. **Primary structure** is the
amino-acid sequence, linked by peptide bonds. **Secondary structure** is local
backbone hydrogen bonding that forms **α-helices** and **β-sheets**;
**tertiary structure** is the full 3D arrangement of one chain; **quaternary
structure** is the assembly of multiple chains into a complex.

The peptide backbone has two main rotatable dihedral angles per residue,
$\phi$ and $\psi$. Steric clashes forbid most combinations, so observed angles
cluster in allowed regions of the **Ramachandran plot** — one region for
right-handed helices, another for β-strands.

```mermaid
flowchart TB
  P["Primary: sequence"] --> S["Secondary: helices & sheets"]
  S --> T["Tertiary: one folded chain"]
  T --> Q["Quaternary: multi-chain complex"]
```

Secondary-structure content correlates with stability. As an illustration, a
helix-stabilising trend can be sketched as a saturating curve of helix fraction
versus a favourable interaction strength:

```plot
{"title": "Helix fraction vs stabilising interaction", "xLabel": "interaction strength", "yLabel": "helix fraction", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "helix fraction", "color": "#16a34a"}]}
```

**Next:** the forces that drive folding.
