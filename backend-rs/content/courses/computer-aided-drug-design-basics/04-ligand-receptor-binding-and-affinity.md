
# Ligand-receptor binding and affinity

A drug (**ligand**, L) and its target (**receptor**, R) associate reversibly:
$\mathrm{R} + \mathrm{L} \rightleftharpoons \mathrm{RL}$. At equilibrium the
**dissociation constant** is
$$K_d = \frac{[\mathrm{R}][\mathrm{L}]}{[\mathrm{RL}]}.$$
A smaller $K_d$ means tighter binding; typical drugs sit in the nanomolar
($10^{-9}\,\mathrm{M}$) range. The fraction of receptor occupied follows a
saturating (Langmuir) isotherm,
$$\theta = \frac{[\mathrm{L}]}{[\mathrm{L}] + K_d},$$
so $K_d$ equals the ligand concentration giving half-maximal occupancy.

Binding is governed by the **Gibbs free energy** $\Delta G = -RT\ln K_a =
RT\ln K_d$, with contributions from hydrogen bonds, salt bridges, van der Waals
contacts and the hydrophobic effect (enthalpy $\Delta H$ and entropy
$T\Delta S$). Shape and chemical **complementarity** between ligand and pocket
maximise favourable contacts.

```mermaid
flowchart LR
  R["Receptor + Ligand"] --> RL["Complex RL"]
  RL --> DG["ΔG = ΔH − TΔS"]
  DG --> KD["Kd = exp(ΔG/RT)"]
```

The occupancy curve is the foundation of pharmacology — note half-saturation at
$[\mathrm{L}] = K_d$:

```plot
{"title": "Receptor occupancy vs ligand concentration", "xLabel": "[L] / Kd", "yLabel": "fractional occupancy", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "theta = [L]/([L]+Kd)", "color": "#2563eb"}]}
```

**Next:** turning occupancy into a measurable dose-response.
