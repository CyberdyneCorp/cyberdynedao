
# Verification, validation and result interpretation

A pretty contour plot is not a correct one. **Verification** asks *did we solve the
equations right?* (mesh convergence, code/patch tests, comparison to analytical
benchmarks). **Validation** asks *did we solve the right equations?* (comparison to
physical experiments). Both are mandatory before trusting an FEM result.

Common pitfalls to interpret carefully:

- **Stress singularities** at sharp re-entrant corners and point loads — stress
  grows without bound as the mesh refines; never report the singular peak, use a
  realistic fillet or a structural stress method.
- **Averaged vs unaveraged stress** — large jumps between adjacent elements
  signal an under-resolved mesh.
- **Units and boundary conditions** — the most frequent source of order-of-
  magnitude errors.

```python
import numpy as np

# Verify a cantilever FEM result against the closed-form tip deflection
P, L, E, I = 1000.0, 2.0, 200e9, 1e-6
delta_theory = P * L ** 3 / (3 * E * I)
delta_fem = 0.01293                       # from the solver (m)
err = abs(delta_fem - delta_theory) / delta_theory * 100
print(f"theory = {delta_theory*1e3:.3f} mm, FEM = {delta_fem*1e3:.3f} mm")
print(f"relative error = {err:.2f} %  -> {'PASS' if err < 5 else 'INVESTIGATE'}")
```

```plot
{"title": "Apparent peak stress diverges at a singularity", "xLabel": "1 / element size", "yLabel": "reported peak stress (MPa)", "xRange": [1, 10], "yRange": [100, 400], "grid": true, "functions": [{"expr": "100 + 30*x", "label": "no convergence (singular corner)", "color": "#dc2626"}]}
```

ASME V&V 10/20 codify this discipline for solid mechanics and CFD.

**Next:** going faster — reduced-order models and ML surrogates.
