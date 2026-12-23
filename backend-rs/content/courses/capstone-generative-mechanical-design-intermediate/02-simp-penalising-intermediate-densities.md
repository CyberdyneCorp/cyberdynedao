
# SIMP: penalising intermediate densities

A true topology problem is discrete (material or void), which is hard to
optimize. **SIMP** (Solid Isotropic Material with Penalisation) relaxes it: each
element's stiffness scales with its density raised to a power $p$:

$$E_e(x_e) = E_{\min} + x_e^{\,p}\,(E_0 - E_{\min}),\qquad p \ge 3$$

With $p = 1$ the stiffness is linear in density and grey (intermediate) material
is "cheap", so the optimizer happily fills with $x_e \approx 0.5$. Penalising with
$p \ge 3$ makes intermediate densities **stiffness-inefficient**: half-dense
material costs half the volume but yields only $0.5^3 = 0.125$ of the stiffness,
so the optimizer is pushed toward crisp 0/1 designs.

```plot
{"title": "SIMP stiffness vs density for several penalties", "xLabel": "density x_e", "yLabel": "relative stiffness E_e/E_0", "xRange": [0, 1], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x", "label": "p = 1 (no penalty)", "color": "#16a34a"}, {"expr": "x^3", "label": "p = 3", "color": "#2563eb"}, {"expr": "x^5", "label": "p = 5", "color": "#dc2626"}]}
```

The element sensitivity of compliance follows directly from the SIMP law and the
self-adjoint property:

$$\frac{\partial c}{\partial x_e} = -p\,x_e^{\,p-1}(E_0 - E_{\min})\,u_e^\top k_0\, u_e$$

where $u_e$ are the element displacements and $k_0$ the unit-stiffness element
matrix. It is always $\le 0$: adding material reduces compliance.

```python
import numpy as np

def simp_stiffness(x, E0=70e3, Emin=1e-3, p=3.0):
    # SIMP interpolation: relative modulus per element density.
    return Emin + x**p * (E0 - Emin)

x = np.array([0.0, 0.5, 1.0])
print(simp_stiffness(x))  # void ~0, grey heavily penalised, solid ~E0
```

**Next:** the optimality-criteria update that moves densities.
