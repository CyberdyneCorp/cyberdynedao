
# Shear force and bending moment diagrams

Beams resist transverse loads through internal **shear force** $V(x)$ and
**bending moment** $M(x)$. These vary along the beam, and the diagrams that plot
them are the central tool of beam design — the peak $M$ locates the most stressed
section. They obey the differential relations:

$$\frac{dV}{dx} = -w(x), \qquad \frac{dM}{dx} = V(x),$$

so distributed load is the slope of $V$, and shear is the slope of $M$. The
moment is extreme where $V=0$.

For a simply supported beam of span $L$ with a central point load $P$, the
reactions are $P/2$ each, shear jumps at midspan, and the moment peaks at
$M_{\max}=PL/4$.

```python
import numpy as np

P, L = 10e3, 4.0                 # N, m
x = np.linspace(0, L, 401)
R = P/2
V = np.where(x < L/2, R, R - P)  # shear
M = np.where(x < L/2, R*x, R*x - P*(x - L/2))
print(f"max |V| = {np.max(np.abs(V))/1e3:.1f} kN")
print(f"max M = {np.max(M)/1e3:.1f} kN*m  (expected PL/4 = {P*L/4/1e3:.1f})")
```

```plot
{"title": "Bending moment, simply supported beam, central load", "xLabel": "position x (m)", "yLabel": "moment M (kN*m)", "xRange": [0, 4], "yRange": [0, 12], "grid": true, "functions": [{"expr": "5*x", "label": "M(x), left half", "color": "#2563eb"}, {"expr": "5*(4-x)", "label": "M(x), right half", "color": "#16a34a"}]}
```

Sign convention: sagging (concave-up) moment is positive. Construct the diagrams
by integrating loads, or by sections — both give the inputs to the flexure
formula next.

**Next:** the stress those moments cause — the flexure formula.
