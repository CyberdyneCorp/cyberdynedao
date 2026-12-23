
# Enzyme kinetics: Michaelis-Menten

Enzymes accelerate reactions by lowering the activation barrier. The canonical
model treats binding then catalysis, $E + S \rightleftharpoons ES \to E + P$,
and under the steady-state assumption yields the **Michaelis-Menten** rate law
$$v = \frac{V_{max}[S]}{K_m + [S]}.$$

Here $V_{max} = k_{cat}[E]_0$ is the saturating velocity and $K_m$ is the
substrate concentration giving half-maximal rate — a measure of apparent affinity.
At low $[S]$ the rate is first-order in substrate; at high $[S]$ it plateaus
because every enzyme is occupied. The ratio $k_{cat}/K_m$ is the **specificity
constant**, gauging catalytic efficiency.

```plot
{"title": "Michaelis-Menten rate vs substrate", "xLabel": "[S] (units of K_m)", "yLabel": "v / V_max", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "v = Vmax[S]/(Km+[S])", "color": "#2563eb"}]}
```

The hyperbola flattens as enzymes saturate — the visual heart of kinetics.
Inhibitors shift $K_m$ (competitive) or $V_{max}$ (non-competitive), the basis of
much drug design.

**Next:** the electrical physics of cells.
