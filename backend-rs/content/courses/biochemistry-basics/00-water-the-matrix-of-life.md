
# Water: the matrix of life

Almost every biochemical reaction happens in water, and water is not a passive
backdrop — its structure shapes biology. Each H₂O molecule is **polar**: oxygen
pulls electron density away from the two hydrogens, leaving a partial negative
charge ($\delta^-$) on O and partial positive ($\delta^+$) on each H. Polar
molecules attract one another through **hydrogen bonds**, weak (~20 kJ/mol) but
collectively powerful links between an O–H or N–H donor and an electronegative
acceptor.

This cohesive network gives water its high boiling point, high heat capacity and
its role as a near-universal solvent for ions and polar (**hydrophilic**)
compounds. Nonpolar (**hydrophobic**) molecules cannot hydrogen-bond, so water
orders around them and the system minimises that ordering by clustering them
together — the **hydrophobic effect**. This entropy-driven force folds proteins
and assembles lipid membranes.

```mermaid
flowchart LR
  W["Polar water molecule"] --> HB["Hydrogen-bond network"]
  HB --> SOL["Dissolves ions and polar solutes"]
  HB --> HE["Hydrophobic effect orders nonpolar groups"]
  HE --> FOLD["Drives protein folding and membrane assembly"]
```

The strength of the hydrophobic effect grows with the buried nonpolar surface
area, roughly linearly — bury more greasy surface, gain more stabilisation:

```plot
{"title": "Hydrophobic stabilisation vs buried surface", "xLabel": "buried nonpolar area (nm^2)", "yLabel": "free-energy gain |ΔG| (kJ/mol)", "xRange": [0, 6], "yRange": [0, 30], "grid": true, "functions": [{"expr": "5*x", "label": "ΔG ≈ 5·area", "color": "#2563eb"}]}
```

**Next:** how water's self-ionisation sets the pH scale.
