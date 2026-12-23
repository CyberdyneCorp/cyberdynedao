
# What molecular recognition means

**Molecular docking** asks a concrete question: given a protein **target** and a
small-molecule **ligand**, how do they fit together, and how strongly do they
stick? The answer underpins most of modern drug discovery, because nearly all
drugs act by binding a protein and changing its behaviour.

Binding is driven by **non-covalent interactions**: hydrogen bonds, salt bridges
(electrostatics), van der Waals contacts and the **hydrophobic effect**, in which
non-polar surfaces associate to release ordered water into bulk solvent. A good
ligand is **complementary** to its pocket in shape *and* chemistry — the old
"lock and key" picture, refined by **induced fit**, where both partners adjust.

```mermaid
flowchart LR
  L["Ligand (small molecule)"] --> C["Complementarity:\nshape + chemistry"]
  P["Protein pocket"] --> C
  C --> B["Bound complex\n(low free energy)"]
```

The strength of binding is a **free energy**, $\Delta G_{bind}$. It balances
enthalpy (favourable contacts) against entropy (lost flexibility and freed water).
Affinity falls off steeply as contacts improve: a modest gain in $\Delta G$ buys a
large gain in occupancy.

```plot
{"title": "Fraction of protein bound vs ligand concentration", "xLabel": "ligand [L]", "yLabel": "fraction bound", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "saturating binding", "color": "#2563eb"}]}
```

Docking tries to *predict* both the geometry (the **pose**) and a *score* that
ranks how good that binding is.

**Next:** turning binding strength into a number — affinity and $\Delta G$.
