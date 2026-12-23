
# Enzyme kinetics and dose response

To make a network quantitative we need rate laws for its edges. The
**Michaelis–Menten** equation describes an enzyme converting substrate S to
product at rate
$$v = \frac{V_{max}\,[S]}{K_m + [S]}$$
where $V_{max}$ is the maximum rate and $K_m$ is the substrate concentration at
half-maximal rate — a measure of affinity. At low $[S]$ the rate is roughly
linear in $[S]$; at high $[S]$ it saturates at $V_{max}$.

Cooperative binding (e.g. a transcription factor binding as a dimer, or
haemoglobin binding oxygen) gives a steeper **Hill** response,
$\theta = \frac{[S]^n}{K^n + [S]^n}$, where the **Hill coefficient** $n$ sets the
sharpness. $n>1$ produces the switch-like dose response that builds toggles and
oscillators.

```mermaid
flowchart LR
  E["Enzyme E"] --> ES["E·S complex"]
  S["Substrate S"] --> ES
  ES --> P["Product P"]
  ES --> E
```

The Michaelis–Menten curve rises then saturates toward $V_{max}$:

```plot
{"title": "Michaelis-Menten kinetics (Vmax=8, Km=2)", "xLabel": "substrate [S]", "yLabel": "rate v", "xRange": [0, 20], "yRange": [0, 8], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "v = Vmax[S]/(Km+[S])", "color": "#2563eb"}]}
```

**Next:** how feedback turns kinetics into dynamic behaviour.
