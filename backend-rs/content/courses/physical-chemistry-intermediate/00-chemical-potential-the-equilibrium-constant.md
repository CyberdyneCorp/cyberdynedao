
# Chemical potential & the equilibrium constant

The **chemical potential** $\mu_i$ is the molar Gibbs energy of species $i$ and
the true driving force for matter to flow or react. For an ideal mixture,

$$\mu_i = \mu_i^\circ + RT \ln a_i,$$

with $a_i$ the **activity** (effectively concentration or partial pressure
relative to a standard state). The reaction Gibbs energy is

$$\Delta_r G = \Delta_r G^\circ + RT \ln Q, \qquad Q = \prod_i a_i^{\nu_i},$$

where $Q$ is the **reaction quotient**. At equilibrium $\Delta_r G = 0$, so
$Q = K$, the **equilibrium constant**, and we obtain the cornerstone relation

$$\Delta_r G^\circ = -RT \ln K.$$

A reaction is product-favoured ($K > 1$) exactly when $\Delta_r G^\circ < 0$.
The driving force $\Delta_r G = RT\ln(Q/K)$ is negative while $Q < K$, reaching
zero at equilibrium:

```plot
{"title": "Reaction driving force vs Q/K (RT=1)", "xLabel": "Q / K", "yLabel": "Δr G (relative)", "xRange": [0.1, 5], "yRange": [-3, 3], "grid": true, "functions": [{"expr": "log(x)", "label": "Δr G = RT ln(Q/K)", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  Q1["Q < K (Δr G < 0)"] -->|"forward reaction"| EQ["Q = K (equilibrium)"]
  Q2["Q > K (Δr G > 0)"] -->|"reverse reaction"| EQ
```

**Next:** how equilibrium shifts with temperature — van 't Hoff.
