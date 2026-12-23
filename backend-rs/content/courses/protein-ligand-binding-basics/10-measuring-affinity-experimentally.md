
# Measuring affinity experimentally

Computed affinities are only useful if validated against experiment. The main
biophysical methods report complementary quantities:

- **Isothermal titration calorimetry (ITC)** measures heat released on
  titration, giving $K_d$, $\Delta H$ and stoichiometry in one experiment — the
  gold standard for the full thermodynamic signature.
- **Surface plasmon resonance (SPR)** measures association/dissociation in real
  time, yielding $k_{on}$, $k_{off}$ and thus kinetics plus $K_d$.
- **Fluorescence / FRET** and **microscale thermophoresis (MST)** track binding
  through optical signal changes versus concentration.
- **Enzyme inhibition assays** give $IC_{50}$, converted to $K_i$ via the
  Cheng-Prusoff relation $K_i = IC_{50}/(1 + [S]/K_m)$.

A binding curve from any of these fits the same saturating isotherm:

```plot
{"title": "Saturable binding curve (signal vs ligand)", "xLabel": "ligand concentration (arb.)", "yLabel": "fractional signal", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+2)", "label": "signal = [L]/([L]+Kd)", "color": "#2563eb"}]}
```

Kinetics matter beyond $K_d$: a long **residence time** ($1/k_{off}$) can give
sustained efficacy even when equilibrium affinity is modest.

**Next:** check what you have learned.
