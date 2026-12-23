
# Procedural growth: L-systems and reaction-diffusion

Some organic structure is best **grown** by rules rather than carved by fields.
Three classics:

- **L-systems**: grammar rewriting that grows plants, trees and vasculature. A
  string of symbols is rewritten each step, then interpreted as turtle graphics.
- **Space colonisation**: branches grow toward scattered attractor points —
  excellent for leaf venation and lung-like networks.
- **Reaction-diffusion (Turing patterns)**: two chemicals diffuse and react to
  form spots and stripes (animal coats, coral).

```mermaid
flowchart LR
  AX["Axiom / seed"] --> RULE["Apply production rules"]
  RULE --> ITER{"Iterate n times?"}
  ITER -- yes --> RULE
  ITER -- no --> INTERP["Interpret as geometry (turtle / branches)"]
  INTERP --> ORG["Organic branching structure"]
```

A Gray-Scott reaction-diffusion step produces Turing patterns from noise:

$$\frac{\partial u}{\partial t}=D_u\nabla^2u-uv^2+F(1-u),\quad
\frac{\partial v}{\partial t}=D_v\nabla^2v+uv^2-(F+k)v.$$

```python
import numpy as np
from scipy.ndimage import laplace

def gray_scott(u, v, Du=0.16, Dv=0.08, F=0.060, k=0.062, steps=2000):
    for _ in range(steps):
        uvv = u * v * v
        u += Du * laplace(u) - uvv + F * (1 - u)
        v += Dv * laplace(v) + uvv - (F + k) * v
    return u, v                          # threshold v -> organic spot/stripe mask
```

Branching networks obey **Murray's law**: at a bifurcation the parent radius
cubes equal the sum of daughter cubes, $r_0^3 = r_1^3 + r_2^3$, minimising
pumping cost. The daughter-to-parent radius ratio for a symmetric split is
$2^{-1/3}\approx 0.794$, and branch radius shrinks geometrically with generation:

```plot
{"title": "Murray's law: vessel radius vs branch generation", "xLabel": "branch generation", "yLabel": "relative radius", "xRange": [0, 8], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "0.794^x", "label": "r ~ 2^(-n/3) per symmetric split", "color": "#2563eb"}]}
```

**Next:** turning fields into printable meshes with marching cubes.
