
# Folding thermodynamics and stability

Folding is an equilibrium between **unfolded** (U) and **native** (N) states.
Its stability is the free-energy difference $\Delta G_{fold} = G_N - G_U$, and
for typical small proteins the native state is favoured by only
20-60 kJ/mol — a small margin from the difference of large opposing terms. The
hydrophobic effect and hydrogen bonding favour folding (enthalpy and solvent
entropy), while the loss of chain **conformational entropy** opposes it.

Stability is measured by **denaturation**: adding urea or guanidinium chloride,
or raising temperature, shifts the equilibrium toward U. From the fraction
unfolded $f_U$ we get $K = f_U/(1 - f_U)$ and $\Delta G = -RT \ln K$. Many small
proteins unfold in an apparently **two-state**, cooperative transition with no
populated intermediates.

```mermaid
flowchart LR
  N["Native"] -->|"denaturant / heat"| U["Unfolded"]
  U -->|"refold"| N
  N --> STAB["dG_fold sets stability margin"]
```

The thermal melting curve is sigmoidal; its midpoint is the **melting
temperature** $T_m$, where half the molecules are unfolded:

```plot
{"title": "Thermal unfolding curve", "xLabel": "temperature (relative)", "yLabel": "fraction unfolded", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "fraction unfolded (Tm at 5)", "color": "#dc2626"}]}
```

**Next:** how chains find the native state — the folding problem.
