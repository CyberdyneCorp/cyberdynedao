
# Rate laws & reaction order

Thermodynamics says *whether*; kinetics says *how fast*. The **rate law**
relates the reaction rate to concentrations:

$$\text{rate} = k\,[A]^m[B]^n,$$

where $k$ is the rate constant and $m, n$ are the **orders** (determined
experimentally, not from stoichiometry). For a **first-order** reaction,
$\text{rate}=k[A]$, integration gives exponential decay:

$$[A](t) = [A]_0\,e^{-kt}, \qquad t_{1/2} = \frac{\ln 2}{k},$$

with a half-life independent of starting concentration. A **second-order**
reaction instead obeys $1/[A] = 1/[A]_0 + kt$, with a concentration-dependent
half-life. First-order decay is the canonical curve:

```plot
{"title": "First-order decay of reactant concentration (k=0.5)", "xLabel": "time t", "yLabel": "[A] / [A]0", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "[A] = [A]0 e^(−kt)", "color": "#2563eb"}]}
```

Identifying the order is a matter of finding which transform of the data is
linear: $\ln[A]$ vs $t$ (first order) or $1/[A]$ vs $t$ (second order).

```mermaid
flowchart LR
  DATA["Concentration vs time data"] --> T1["ln[A] linear?"]
  DATA --> T2["1/[A] linear?"]
  T1 -->|"yes"| O1["First order"]
  T2 -->|"yes"| O2["Second order"]
```

**Next:** why rate constants explode with temperature — Arrhenius.
