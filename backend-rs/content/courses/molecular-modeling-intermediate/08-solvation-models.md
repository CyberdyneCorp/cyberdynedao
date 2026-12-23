
# Solvation models

Molecules rarely live in vacuum. **Solvation** — usually by water — reshapes the
energy landscape, screens electrostatics and drives the hydrophobic effect. Modeling
it well is essential for realistic energies and binding.

Two families dominate. **Explicit solvent** places real water molecules (models such
as **TIP3P, TIP4P, SPC/E**) plus counter-ions in a periodic box around the solute;
it is accurate but adds thousands of atoms and cost. **Implicit solvent** replaces
water with a continuum dielectric: **Poisson–Boltzmann (PB)** solves the
electrostatics rigorously, while **Generalized Born (GB)** approximates it cheaply,
and a surface-area term ($\gamma \cdot \text{SASA}$) models the nonpolar cost of
making a cavity. The combination **MM/PBSA** and **MM/GBSA** is widely used to
estimate binding free energies.

```mermaid
flowchart LR
  SOLV["Solvation model"] --> EXP["Explicit: TIP3P / SPC/E + ions"]
  SOLV --> IMP["Implicit: continuum dielectric"]
  IMP --> PB["Poisson-Boltzmann"]
  IMP --> GB["Generalized Born"]
  PB --> SASA["+ nonpolar SASA term"]
  GB --> SASA
```

A key effect is **dielectric screening**: in water (dielectric constant $\approx 80$)
a charge–charge interaction is damped roughly as $1/\varepsilon r$, far weaker than in
vacuum. The screened Coulomb energy decays much faster with distance:

```plot
{"title": "Electrostatic energy: vacuum vs water", "xLabel": "distance r (scaled)", "yLabel": "interaction energy (relative)", "xRange": [1, 6], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1/x", "label": "vacuum ~ 1/r", "color": "#dc2626"}, {"expr": "1/(80*x)", "label": "water ~ 1/(80 r)", "color": "#2563eb"}]}
```

**Next:** checking whether a finished model is geometrically sane.
