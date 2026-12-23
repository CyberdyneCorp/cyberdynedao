
# Coordination chemistry

A **coordination compound** is a central **metal** ion bonded to surrounding
**ligands** — Lewis bases donating electron pairs into the metal's empty
orbitals. The number of donor atoms is the **coordination number** (commonly 4
or 6), setting the geometry (tetrahedral, square planar, octahedral).

```mermaid
flowchart LR
  M["metal centre (Lewis acid)"] --> L1["ligand 1 (Lewis base)"]
  M --> L2["ligand 2"]
  M --> L3["ligand n"]
  L1 -.->|donate lone pair| M
```

**Ligands** range from monodentate (NH$_3$, Cl$^-$) to **polydentate chelators**
(ethylenediamine, EDTA) that wrap the metal. Chelation gives a large stability
boost — the **chelate effect**, driven mostly by entropy as one big ligand
releases several small ones.

Nomenclature, isomerism (geometric *cis/trans*, optical $\Delta/\Lambda$) and
**18-electron counting** organise the field. The stepwise formation constants
$K_1, K_2, \dots$ multiply to an overall $\beta_n$; the fraction of metal bound
rises sigmoidally with ligand concentration:

```plot
{"title": "Fraction of metal complexed vs ligand concentration", "xLabel": "ligand concentration (arb.)", "yLabel": "fraction bound", "xRange": [0.1, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "saturating binding", "color": "#2563eb"}]}
```

Coordination chemistry underpins catalysis, pigments, MRI contrast agents and
metalloenzymes.

**Next:** how d-orbitals split — crystal field theory.
