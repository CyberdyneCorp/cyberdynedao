
# Column buckling and stability

A slender column can fail by **buckling** — a sudden sideways collapse — long
before its material yields. The **Euler critical load** for a pin-ended column is:

$$P_{cr} = \frac{\pi^2 E I}{(K L)^2},$$

where $KL$ is the **effective length** ($K=1$ pinned-pinned, $0.5$ fixed-fixed,
$2$ fixed-free). Buckling depends on stiffness $EI$ and geometry, *not* on
material strength. Dividing by area gives the critical stress in terms of the
**slenderness ratio** $KL/r$ (with $r=\sqrt{I/A}$ the radius of gyration):

$$\sigma_{cr} = \frac{\pi^2 E}{(KL/r)^2}.$$

```plot
{"title": "Critical buckling load vs column length (Euler)", "xLabel": "length L (m)", "yLabel": "P_cr (kN)", "xRange": [1, 5], "yRange": [0, 200], "grid": true, "functions": [{"expr": "200/x^2", "label": "P_cr = pi^2 E I / (KL)^2", "color": "#2563eb"}]}
```

The inverse-square dependence is dramatic — long columns are vastly weaker. Above
a transition slenderness, real columns yield before Euler buckling, so codes use
the **Johnson parabola** or column curves for intermediate columns.

```python
import numpy as np

E, I = 200e9, 4.9e-7      # Pa, m^4
K, L = 1.0, 3.0
P_cr = np.pi**2*E*I/(K*L)**2
A = 2.5e-3
r = np.sqrt(I/A)
print(f"P_cr = {P_cr/1e3:.1f} kN, slenderness KL/r = {K*L/r:.0f}")
```

**Next:** predicting failure under general stress — failure theories.
