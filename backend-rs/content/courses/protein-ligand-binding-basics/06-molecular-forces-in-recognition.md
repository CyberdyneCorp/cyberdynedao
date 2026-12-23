
# Molecular forces in recognition

Binding is the sum of many weak, non-covalent interactions acting over the
contact surface. The main contributors are:

- **Hydrogen bonds** (~1–5 kcal/mol each) between donors (N–H, O–H) and
  acceptors (O, N); directional and central to specificity.
- **Electrostatic / salt bridges** between charged groups (e.g. a ligand
  carboxylate and a protein arginine); strong but screened by water.
- **Van der Waals** contacts — weak per atom but numerous; shape complementarity
  ("lock and key") maximises them.
- **The hydrophobic effect** — burying nonpolar surface to release structured
  water; the dominant driver for many drugs.

The Lennard-Jones potential captures the vdW balance of attraction and repulsion:

$$V_{LJ}(r) = 4\varepsilon\left[\left(\frac{\sigma}{r}\right)^{12} - \left(\frac{\sigma}{r}\right)^{6}\right]$$

```plot
{"title": "Lennard-Jones potential (ε=1, σ=1)", "xLabel": "distance r/σ", "yLabel": "V (units of ε)", "xRange": [0.9, 2.5], "yRange": [-1.2, 2], "grid": true, "functions": [{"expr": "4*((1/x)^12 - (1/x)^6)", "label": "V_LJ(r)", "color": "#dc2626"}]}
```

The minimum sits near $r \approx 1.12\,\sigma$, the ideal contact distance; closer
contacts clash sterically, farther ones lose attraction.

**Next:** how proteins move to accommodate ligands.
