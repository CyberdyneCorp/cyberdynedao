
# Saturation curves: Michaelis-Menten and binding

Many biological responses **saturate**: increasing the input keeps raising the
output, but with diminishing returns toward a ceiling. The archetype is enzyme
kinetics. The **Michaelis-Menten** equation relates reaction velocity $v$ to
substrate concentration $[S]$:
$$v = \frac{V_{max}[S]}{K_m + [S]}$$
Here $V_{max}$ is the maximum velocity (all enzyme saturated) and $K_m$ the
**Michaelis constant**: the substrate concentration at which $v = V_{max}/2$.
A small $K_m$ means the enzyme reaches half-speed at low substrate — high
apparent affinity.

The same hyperbola describes **ligand binding** to a receptor: the fraction of
sites bound is $\frac{[L]}{K_d + [L]}$, where $K_d$ is the dissociation
constant. At low input the curve is nearly linear; at high input it flattens
toward its maximum.

```plot
{"title": "Michaelis-Menten saturation (Vmax=8, Km=2)", "xLabel": "[S] (uM)", "yLabel": "v (uM/s)", "xRange": [0, 30], "yRange": [0, 8], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "v = Vmax[S]/(Km+[S])", "color": "#16a34a"}]}
```

```mermaid
flowchart LR
  E[Enzyme E] -->|+ S| ES[Complex ES] -->|catalysis| P[Product P]
  ES -->|release| E
```

**Next:** S-shaped dose-response and cooperative curves.
