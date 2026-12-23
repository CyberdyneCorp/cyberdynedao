
# Tertiary and quaternary structure

**Tertiary structure** is the full three-dimensional fold of a single
polypeptide — how its helices, sheets and loops pack together. The dominant
driving force is the **hydrophobic effect**: nonpolar side chains bury into a
water-excluded **core**, while polar and charged residues face the solvent.
Additional stabilisers include hydrogen bonds, salt bridges, van der Waals
contacts and covalent **disulfide bonds** between cysteines.

Recurring tertiary arrangements are **domains** and **folds** (e.g. the
Rossmann fold, the TIM barrel, immunoglobulin folds). **Quaternary structure**
arises when multiple polypeptide chains (**subunits**) assemble — haemoglobin is
an $\alpha_2\beta_2$ tetramer, for instance.

```mermaid
flowchart TB
  PRI["Primary: sequence"] --> SEC["Secondary: helices/sheets"]
  SEC --> TER["Tertiary: 3D fold, buried core"]
  TER --> QUAT["Quaternary: subunit assembly"]
```

Burying nonpolar surface area releases ordered water and stabilises the fold;
the free-energy gain grows roughly with buried area before other effects level
it off:

```plot
{"title": "Folding stabilisation vs buried core area", "xLabel": "buried nonpolar area (nm^2)", "yLabel": "stabilisation |dG| (kJ/mol)", "xRange": [0, 8], "yRange": [0, 35], "grid": true, "functions": [{"expr": "30*x/(x+2)", "label": "stabilisation", "color": "#2563eb"}]}
```

**Next:** how three-dimensional shape creates biological function.
