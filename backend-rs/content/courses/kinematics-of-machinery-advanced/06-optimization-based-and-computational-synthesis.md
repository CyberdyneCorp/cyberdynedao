
# Optimization-based and computational synthesis

Precision-point methods give only a handful of exact points. **Optimization
synthesis** instead minimizes a continuous error over the whole task. Define
design variables $\mathbf{x}$ (link lengths, pivot locations, crank offset) and
minimize the deviation between the generated and target curves:

$$\min_{\mathbf{x}} \; \sum_{k=1}^{m} \big\| \mathbf{p}_{gen}(\mathbf{x},\theta_k) - \mathbf{p}_{target,k} \big\|^2$$

subject to Grashof, transmission-angle and assembly (non-defect) constraints. The
landscape is **nonconvex** with many local minima and infeasible "circuit defect"
regions, so global/stochastic methods (genetic algorithms, particle swarm,
differential evolution) plus a local polish work well.

```python
import numpy as np
from scipy.optimize import differential_evolution

target = np.array([[ ... ]])    # desired coupler-curve points

def cost(x):
    pts = coupler_curve(x)      # forward kinematics of candidate linkage
    err = np.sum((pts - target)**2)
    if not grashof_ok(x) or min_transmission_angle(x) < np.radians(40):
        err += 1e3              # penalty for defective/poor designs
    return err

bounds = [(0.5, 5)]*4 + [(-3, 3)]*4
res = differential_evolution(cost, bounds, tol=1e-6, seed=0)
```

Typical convergence of the objective decays roughly exponentially with
generations:

```plot
{"title": "Synthesis objective vs optimizer generation", "xLabel": "generation", "yLabel": "coupler-curve error", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "error ~ exp(-0.4 g)", "color": "#16a34a"}]}
```

Modern toolchains add **surrogate models** and **machine-learned** atlases of
coupler curves to seed the search, cutting forward-kinematic evaluations by orders
of magnitude.

**Next:** simulating the full machine with multibody dynamics and AI surrogates.
