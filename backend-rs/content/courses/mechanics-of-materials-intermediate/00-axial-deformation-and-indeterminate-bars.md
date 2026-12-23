
# Axial deformation and indeterminate bars

For a prismatic bar with internal force $N$, the axial deformation is
$\delta = NL/(AE)$; for segments or varying load,

$$\delta = \sum_i \frac{N_i L_i}{A_i E_i} \quad\text{or}\quad
\delta = \int_0^L \frac{N(x)}{A(x)\,E}\,dx.$$

When the supports impose more reactions than statics can solve, the bar is
**statically indeterminate**: equilibrium alone is not enough. The recipe adds a
**compatibility** equation (a geometric constraint on deformation) plus the
**force-deformation** law. A bar fixed at both ends loaded at mid-span, for
example, splits the load between segments so the two ends do not move:
$\delta_{AB}+\delta_{BC}=0$.

```python
import numpy as np

# Bar fixed at both ends (A and C), axial load P applied at point B.
E = 200e9            # Pa (steel)
A = 1e-4             # m^2
L1, L2 = 0.6, 0.4    # m, segments AB and BC
P = 50e3             # N applied at B (toward C)

# Unknown: reaction R_A. Compatibility: total elongation = 0.
# delta = R_A*L1/(A E) + (R_A - P)*L2/(A E) = 0  ->  R_A*(L1+L2) = P*L2
R_A = P * L2 / (L1 + L2)
R_C = P - R_A
print(f"R_A = {R_A/1e3:.1f} kN, R_C = {R_C/1e3:.1f} kN")
sigma_AB = R_A / A / 1e6
print(f"stress AB = {sigma_AB:.1f} MPa")
```

The reactions split in inverse proportion to segment lengths (stiffness in
parallel). Thermal effects add a term $\delta_T=\alpha\,\Delta T\,L$, which in a
restrained bar generates large **thermal stress** $\sigma=E\alpha\,\Delta T$.

```plot
{"title": "Axial elongation vs load (delta = NL/AE)", "xLabel": "load N (kN)", "yLabel": "elongation delta (mm)", "xRange": [0, 100], "yRange": [0, 3], "grid": true, "functions": [{"expr": "0.03*x", "label": "delta = NL/AE", "color": "#2563eb"}]}
```

**Next:** twisting members — torsion of circular shafts.
