
# Chemical bonding basics

Atoms bond to lower their energy, often approaching a full **octet** of valence
electrons. Three idealised bond types span a continuum set by the
**electronegativity difference** $\Delta\chi$:

| Bond | Mechanism | $\Delta\chi$ | Example |
|------|-----------|--------------|---------|
| **Ionic** | electron transfer, electrostatic attraction | large (> ~1.7) | NaCl |
| **Polar covalent** | unequal sharing | intermediate | H$_2$O |
| **Nonpolar covalent** | equal sharing | ~0 | N$_2$ |

```mermaid
flowchart LR
  A["Two atoms"] --> B{"electronegativity difference?"}
  B -->|large| C["Ionic: transfer e-"]
  B -->|intermediate| D["Polar covalent"]
  B -->|small| E["Nonpolar covalent"]
```

**Lewis structures** track valence electrons as bonding pairs and lone pairs.
**VSEPR theory** then predicts geometry: electron domains repel and spread out,
so 2 domains give linear ($180°$), 3 trigonal planar ($120°$), 4 tetrahedral
($109.5°$). Lone pairs compress angles — water is bent at about $104.5°$.

Bond strength rises and bond length shrinks as bond order increases (single <
double < triple). A Morse-like potential captures the energy well of a bond:

```plot
{"title": "Bond energy well (Morse-like potential)", "xLabel": "internuclear distance (arb.)", "yLabel": "potential energy", "xRange": [0.5, 5], "yRange": [-5, 5], "grid": true, "functions": [{"expr": "5*(exp(-2*(x-1))-2*exp(-(x-1)))", "label": "V(r)", "color": "#16a34a"}]}
```

**Next:** counting atoms with the mole and stoichiometry.
