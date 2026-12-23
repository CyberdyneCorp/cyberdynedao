
# Mesh convergence and discretisation error

FEA approximates a continuum with a finite mesh, so every result carries
**discretisation error**. Coarse meshes are too stiff and *under*-predict stress,
especially at fillets and holes where gradients are steep. A **mesh convergence
study** refines element size $h$ and watches a quantity of interest (peak von
Mises stress, max deflection) until it stops changing:

$$\text{error} \approx C\, h^{\,k}\;\longrightarrow\; 0 \text{ as } h \to 0$$

where $k$ depends on element order. You accept the mesh once successive
refinements change the result by less than a tolerance (e.g. 2–5%).

```plot
{"title": "Peak stress converges as mesh is refined", "xLabel": "elements per fillet (1/h)", "yLabel": "peak von Mises (MPa)", "xRange": [1, 12], "yRange": [120, 260], "grid": true, "functions": [{"expr": "240-130*exp(-0.5*x)", "label": "converging peak stress", "color": "#dc2626"}]}
```

Practical guidance:

- Use **quadratic** elements; they converge faster than linear at the same node
  count and avoid shear locking.
- Refine **locally** at stress raisers (fillets, the boss/web junction) rather
  than globally — cheaper for the same accuracy.
- Watch for **singularities** at sharp re-entrant corners, where stress never
  converges; round them or interpret with care.

```python
import numpy as np

stress = np.array([170, 205, 224, 233, 238, 240])  # peak vs refinement level
rel_change = np.abs(np.diff(stress)) / stress[1:]
print("converged when below tol:", rel_change)      # ~0.008 at the end -> stop
```

**Next:** the failure criterion that turns stress into a pass/fail.
