
# Absolute binding free energy with restraints

Relative FEP compares two ligands; **absolute binding free energy (ABFE)**
computes $\Delta G_{bind}$ for one ligand directly by alchemically **decoupling**
it from the protein and from solvent, then taking the difference via a
thermodynamic cycle.

The problem: as the ligand's interactions vanish, it wanders out of the pocket,
making the integral diverge and sampling impossible. The solution is the
**double-decoupling method (DDM)** with **Boresch restraints** — a set of
distance, angle and dihedral restraints that hold the decoupling ligand in place.
The known analytical free energy of those restraints is then subtracted:

$$\Delta G_{bind} = -\big(\Delta G_{decouple}^{site} - \Delta G_{decouple}^{bulk} + \Delta G_{restraint}\big)$$

```mermaid
flowchart LR
  B["Ligand bound (restrained)"] --> D1["Decouple in site"]
  D1 --> G1["Ligand off, restraints on"]
  G1 --> RR["Release restraints (analytic)"]
  F["Ligand in bulk"] --> D2["Decouple in solvent"]
  RR --> CYC["Cycle: ΔG_bind"]
  D2 --> CYC
```

The standard-state correction ties the result to $1$ M, and restraint strength
must be chosen so the bound ensemble is well sampled yet the analytic correction
stays valid:

```plot
{"title": "Restraint free-energy correction vs restraint strength", "xLabel": "force constant (arb.)", "yLabel": "ΔG_restraint (kcal/mol)", "xRange": [0.5, 20], "yRange": [0, 8], "grid": true, "functions": [{"expr": "1.5*log(x)+1", "label": "ΔG_restraint ∝ ln(k)", "color": "#16a34a"}]}
```

ABFE handles diverse, non-congeneric ligands and even fragments, at higher cost
and care than relative FEP.

**Next:** enhanced sampling for slow degrees of freedom.
