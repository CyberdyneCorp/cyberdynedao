
# Enzyme kinetics: Michaelis-Menten

Enzymes accelerate reactions by lowering the activation barrier. The
**Michaelis–Menten** model assumes a fast-forming enzyme–substrate complex,
$E + S \rightleftharpoons ES \rightarrow E + P$, and the steady-state assumption
($d[ES]/dt \approx 0$) yields the rate law:

$$v = \frac{V_{max}[S]}{K_m + [S]}.$$

Here $V_{max} = k_{cat}[E]_T$ is the saturating velocity and $K_m$ is the
substrate concentration at half-maximal rate. At $[S] \ll K_m$ the rate is
first-order in substrate; at $[S] \gg K_m$ it saturates. The hyperbola:

```plot
{"title": "Michaelis-Menten saturation kinetics", "xLabel": "[S] (relative to Km)", "yLabel": "v (fraction of Vmax)", "xRange": [0, 10], "yRange": [0, 9], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "v = Vmax[S]/(Km+[S])", "color": "#2563eb"}]}
```

The **specificity constant** $k_{cat}/K_m$ ranks catalytic efficiency and is
bounded by diffusion (~$10^8$–$10^9$ M⁻¹s⁻¹). The **Lineweaver–Burk** double
reciprocal $1/v$ vs $1/[S]$ linearises the data and distinguishes inhibition
types: **competitive** inhibitors raise apparent $K_m$ (same $V_{max}$),
**noncompetitive** lower $V_{max}$ (same $K_m$).

```mermaid
flowchart LR
  E["E + S"] --> ES["ES complex"]
  ES --> P["E + P"]
  INH["competitive inhibitor"] --> E
```

**Next:** moving solutes across the membrane.
