
# Michaelis-Menten kinetics

The standard model of single-substrate enzymes assumes
$\mathrm{E} + \mathrm{S} \rightleftharpoons \mathrm{ES} \to \mathrm{E} +
\mathrm{P}$. Applying the steady-state approximation to [ES] gives the
**Michaelis–Menten equation** relating initial velocity $v_0$ to substrate
concentration $[\mathrm{S}]$:

$$v_0 = \frac{V_{max}\,[\mathrm{S}]}{K_m + [\mathrm{S}]}.$$

Here $V_{max} = k_{cat}[\mathrm{E}]_{\text{total}}$ is the saturating rate and
$K_m$ is the substrate concentration giving half-maximal velocity. A small $K_m$
signals tight substrate binding. The curve is a rectangular hyperbola — linear
at low $[\mathrm{S}]$, saturating at high $[\mathrm{S}]$:

```plot
{"title": "Michaelis–Menten saturation curve", "xLabel": "substrate [S] (mM)", "yLabel": "initial velocity v0", "xRange": [0, 20], "yRange": [0, 10], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "v0 = Vmax[S]/(Km+[S])", "color": "#2563eb"}]}
```

The ratio $k_{cat}/K_m$ is the **specificity constant**, a measure of catalytic
efficiency that is bounded above by the diffusion limit (~$10^8$–$10^9\,
\mathrm{M^{-1}s^{-1}}$). To extract parameters historically one linearised the
data — the **Lineweaver–Burk** double-reciprocal plot $1/v_0$ versus
$1/[\mathrm{S}]$ gives a straight line of slope $K_m/V_{max}$ — though nonlinear
regression is now preferred because the reciprocal distorts error.

```mermaid
flowchart LR
  DATA["v0 vs [S] data"] --> FIT["Nonlinear fit"]
  FIT --> KM["Km (affinity)"]
  FIT --> VM["Vmax → kcat"]
  KM --> EFF["kcat/Km efficiency"]
  VM --> EFF
```

**Next:** how inhibitors reshape these kinetics — the basis of pharmacology.
