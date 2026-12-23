
# Solvation: explicit & implicit water

Biomolecules live in water, so most MD adds **solvent**. In **explicit
solvation** the box is filled with thousands of water molecules using models like
**TIP3P, TIP4P, SPC/E** — rigid point-charge geometries fit to reproduce water's
density, dielectric and structure. Counter-ions (Na+, Cl-) neutralise net charge
and set ionic strength. Explicit water is accurate but expensive: most atoms in a
typical simulation are water.

**Implicit solvation** replaces water with a continuum dielectric, modelling
solvation free energy with **Generalized Born (GB)** or **Poisson–Boltzmann (PB)**
theory plus a surface-area term for the nonpolar cost. It is far cheaper and
removes solvent viscosity (faster conformational sampling) but loses specific
water-mediated contacts and hydrodynamics.

The radial distribution function $g(r)$ of explicit water shows clear hydration
shells — peaks where neighbouring molecules pack:

```plot
{"title": "Water structure: radial distribution function g(r)", "xLabel": "distance r (relative)", "yLabel": "g(r)", "xRange": [0.5, 6], "yRange": [0, 3], "grid": true, "functions": [{"expr": "1 + 1.5*exp(-(x-1)*(x-1))*cos(2*(x-1))", "label": "first/second hydration shells", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  SOL["Solvation"] --> EXP["Explicit: TIP3P/SPC/E + ions"]
  SOL --> IMP["Implicit: GB / Poisson-Boltzmann"]
  EXP --> ACC["accurate, expensive"]
  IMP --> FAST["fast, no specific waters"]
```

**Next:** the equilibration-to-production workflow.
