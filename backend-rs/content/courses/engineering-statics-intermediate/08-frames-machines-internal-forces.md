
# Frames, machines & internal forces

**Frames** (stationary, e.g. a stepladder) and **machines** (moving, e.g.
pliers) contain **multi-force members** — members loaded at more than two points,
so they carry shear and bending as well as axial force. They are dismembered:
each member gets its own FBD, and Newton's third law links shared pins ($\mathbf{F}$
on one is $-\mathbf{F}$ on the other).

Inside a beam, the internal loads are the **shear force** $V$ and **bending
moment** $M$. They are tied by

$$\frac{dV}{dx} = -w(x), \qquad \frac{dM}{dx} = V(x),$$

so for a simply supported beam with a central point load the bending moment rises
linearly to a peak under the load and falls back to zero — the basis of the
shear-force and bending-moment diagrams (SFD/BMD):

```plot
{"title": "Bending moment along a beam, central point load (P=1000 N, L=4 m)", "xLabel": "position x (m)", "yLabel": "bending moment M (N*m)", "xRange": [0, 4], "yRange": [0, 1100], "grid": true, "functions": [{"expr": "500*x - 1000*abs(x-2)*0.5 - 250*abs(x-2)", "label": "M(x)", "color": "#dc2626"}]}
```

A compact way to build the SFD/BMD numerically:

```python
import numpy as np

L, P = 4.0, 1000.0          # span (m), central load (N)
RA = RB = P/2               # symmetric reactions
x = np.linspace(0, L, 401)
V = np.where(x < L/2, RA, RA - P)              # shear force
M = np.where(x < L/2, RA*x, RA*x - P*(x-L/2))  # bending moment
print(f"Max |V| = {np.abs(V).max():.0f} N, Max M = {M.max():.0f} N*m")
```

**Next:** check your command of the quantitative methods.
