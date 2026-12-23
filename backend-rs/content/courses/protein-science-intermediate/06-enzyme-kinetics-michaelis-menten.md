
# Enzyme kinetics: Michaelis-Menten

Enzymes accelerate reactions by lowering the activation barrier without being
consumed. The **Michaelis-Menten** model treats catalysis as $\mathrm{E} +
\mathrm{S} \rightleftharpoons \mathrm{ES} \to \mathrm{E} + \mathrm{P}$. Under the
**steady-state assumption** ($d[\mathrm{ES}]/dt \approx 0$) the initial velocity
is

$$v = \frac{V_{max}[\mathrm{S}]}{K_m + [\mathrm{S}]},$$

where $V_{max} = k_{cat}[\mathrm{E}]_T$ is the maximum rate and $K_m$ is the
substrate concentration giving half-maximal velocity. At low $[\mathrm{S}]$ the
rate is first-order in substrate; at high $[\mathrm{S}]$ it saturates at
$V_{max}$.

The **turnover number** $k_{cat}$ is reactions per active site per second, and
the **specificity constant** $k_{cat}/K_m$ measures catalytic efficiency,
bounded by the diffusion limit (~$10^8$-$10^9\,\mathrm{M^{-1}s^{-1}}$).

```mermaid
flowchart LR
  ES1["E + S"] --> ESc["ES complex"]
  ESc --> EP["E + P"]
  ESc -.->|"k_-1"| ES1
```

The hyperbolic dependence of rate on substrate is the signature of saturable,
single-site catalysis:

```plot
{"title": "Michaelis-Menten rate vs substrate", "xLabel": "[S] (relative to Km)", "yLabel": "v (relative to Vmax)", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "8*x/(2+x)/8", "label": "v = Vmax[S]/(Km+[S])", "color": "#2563eb"}]}
```

**Next:** linearising kinetics and analysing inhibition.
