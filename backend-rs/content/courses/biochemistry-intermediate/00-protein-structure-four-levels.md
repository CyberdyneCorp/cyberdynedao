
# Protein structure: four levels

A protein's function follows from its three-dimensional shape, organised in four
hierarchical levels. **Primary structure** is the amino-acid sequence — the
covalent order set by the gene. **Secondary structure** is local backbone
folding stabilised by hydrogen bonds: the $\alpha$-helix (3.6 residues per turn)
and the $\beta$-sheet of extended strands. **Tertiary structure** is the full
three-dimensional fold of one chain, driven mainly by the hydrophobic effect
burying nonpolar side chains, with help from disulfide bonds, salt bridges and
hydrogen bonds. **Quaternary structure** is the assembly of multiple subunits,
as in haemoglobin's four chains.

```mermaid
flowchart LR
  P["Primary: sequence"] --> S["Secondary: α-helix / β-sheet"]
  S --> T["Tertiary: 3D fold of one chain"]
  T --> Q["Quaternary: multi-subunit assembly"]
  Q --> FN["Biological function"]
```

Folding is a thermodynamic search for the lowest free-energy state, but the
native fold is only marginally stable (often 20–60 kJ/mol). **Denaturation** by
heat, pH or chaotropes unfolds proteins cooperatively: stability drops sharply
once a melting temperature is passed, giving a sigmoidal unfolding transition:

```plot
{"title": "Two-state protein unfolding vs denaturant", "xLabel": "denaturant (M, shifted)", "yLabel": "fraction unfolded", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "fraction unfolded", "color": "#dc2626"}]}
```

The same sequence-to-structure logic underlies cooperativity, allostery and the
prediction problem that AI now tackles.

**Next:** how enzymes turn structure into catalytic power.
