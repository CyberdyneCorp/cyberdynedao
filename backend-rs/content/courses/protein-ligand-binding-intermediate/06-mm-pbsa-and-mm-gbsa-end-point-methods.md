
# MM/PBSA and MM/GBSA end-point methods

End-point methods estimate $\Delta G_{bind}$ from simulations of only the two end
states (complex and free partners), without an alchemical path. The free energy
of each state combines gas-phase MM energy, a solvation free energy, and an
entropy term:

$$\Delta G_{bind} = \Delta E_{MM} + \Delta G_{solv} - T\Delta S$$

In **MM/PBSA** the polar solvation is the **Poisson-Boltzmann** electrostatic
free energy; in **MM/GBSA** it is the faster **Generalized Born** approximation.
A nonpolar term, proportional to buried surface area, captures the hydrophobic
contribution:

```mermaid
flowchart LR
  MD["MD trajectory of complex"] --> S["Extract snapshots"]
  S --> MM["Gas-phase MM energy ΔE_MM"]
  S --> PB["Polar solvation (PB or GB)"]
  S --> NP["Nonpolar term γ·SASA"]
  MM --> SUM["ΔG_bind = ΔE_MM + ΔG_solv − TΔS"]
  PB --> SUM
  NP --> SUM
```

The nonpolar term scales with the solvent-accessible surface area buried on
binding:

```plot
{"title": "Nonpolar solvation vs buried surface area", "xLabel": "buried SASA (100 Å²)", "yLabel": "−ΔG_nonpolar (kcal/mol)", "xRange": [0, 10], "yRange": [0, 8], "grid": true, "functions": [{"expr": "0.72*x", "label": "γ·ΔSASA (γ≈0.0072)", "color": "#16a34a"}]}
```

MM/GBSA is cheaper and widely used for **relative** ranking of congeneric series,
but absolute accuracy is limited and results are sensitive to the dielectric
constant and entropy treatment.

**Next:** estimating the entropy term.
