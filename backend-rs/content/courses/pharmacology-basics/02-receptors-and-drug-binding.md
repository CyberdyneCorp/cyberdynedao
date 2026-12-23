
# Receptors and drug binding

A **receptor** is a macromolecule — usually a protein — that a drug binds to
produce a response. Binding is governed by the law of mass action. For a drug
$D$ binding receptor $R$ to form complex $DR$, equilibrium is set by the
**dissociation constant** $K_d = \frac{[D][R]}{[DR]}$. A smaller $K_d$ means
tighter binding (higher affinity); $K_d$ equals the free drug concentration
that occupies half the receptors.

Fractional occupancy follows a **rectangular hyperbola** in concentration:

$$\text{occupancy} = \frac{[D]}{[D] + K_d}$$

This saturating shape — many receptors are finite — is why higher doses give
ever-smaller extra binding. Binding forces are mostly reversible and
non-covalent: hydrogen bonds, ionic and van der Waals interactions, and the
hydrophobic effect. The receptor's three-dimensional pocket gives **chemical
and stereoselectivity** — often only one enantiomer fits.

The four major receptor superfamilies are **ligand-gated ion channels**,
**G-protein-coupled receptors (GPCRs)**, **enzyme-linked receptors** (e.g.
receptor tyrosine kinases) and **nuclear receptors**.

```plot
{"title": "Fractional receptor occupancy vs concentration", "xLabel": "free drug concentration", "yLabel": "fraction bound", "xRange": [0,10], "yRange": [0,1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "occupancy (Kd=1)", "color": "#2563eb"}]}
```

**Next:** agonists and antagonists.
