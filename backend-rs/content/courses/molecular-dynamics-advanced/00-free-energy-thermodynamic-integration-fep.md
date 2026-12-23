
# Free energy: thermodynamic integration & FEP

The quantity that decides binding, folding and solubility is the **free energy
difference** $\Delta G$, not the potential energy. Free energies cannot be read
off a single trajectory because they include entropy. Two rigorous alchemical
methods dominate.

**Thermodynamic integration (TI)** couples states $A$ and $B$ with a parameter
$\lambda$ and integrates the average derivative of the Hamiltonian:

$$\Delta G = \int_0^1 \left\langle \frac{\partial H}{\partial \lambda} \right\rangle_\lambda \, d\lambda.$$

**Free energy perturbation (FEP)** uses the Zwanzig exponential-averaging
identity between neighbouring $\lambda$ windows:

$$\Delta G = -k_B T \ln \left\langle e^{-(H_B - H_A)/k_B T} \right\rangle_A.$$

Both need good overlap between windows; **Bennett acceptance ratio (BAR)** and
**MBAR** combine all windows optimally and are the modern standard. Relative
binding free energies (FEP+) now guide drug design.

The TI integrand $\langle \partial H / \partial \lambda \rangle$ is integrated
across the alchemical path; the area under it is $\Delta G$:

```plot
{"title": "Thermodynamic integration: dH/dlambda along the path", "xLabel": "coupling parameter lambda", "yLabel": "<dH/dlambda>", "xRange": [0, 1], "yRange": [-5, 5], "grid": true, "functions": [{"expr": "4*cos(3.14159*x)", "label": "area under curve = Delta G", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  A["State A"] --> L["lambda windows 0 -> 1"]
  L --> B["State B"]
  L --> TI["TI: integrate <dH/dl>"]
  L --> FEP["FEP: exp-average"]
  TI --> G["Delta G"]
  FEP --> G
```

**Next:** biasing the sampling to cross high barriers.
