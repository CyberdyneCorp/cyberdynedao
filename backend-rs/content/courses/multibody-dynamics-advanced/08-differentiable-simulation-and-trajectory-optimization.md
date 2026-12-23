
# Differentiable simulation and trajectory optimization

If you can compute gradients *through* a multibody simulation, you can use gradient-based optimization for design and control. **Differentiable simulators** (Drake's AutoDiff, Brax, MuJoCo MJX, Tiny Differentiable Simulator) propagate analytic or automatic derivatives of the dynamics, giving $\partial \ddot{\mathbf q}/\partial(\mathbf q,\dot{\mathbf q},\boldsymbol\tau)$ cheaply.

**Trajectory optimization** then finds an input history minimizing a cost subject to the dynamics as constraints. **Direct collocation** discretizes states and controls at knot points and enforces the equations of motion as defect constraints, handing the large sparse NLP to an SQP/interior-point solver (IPOPT, SNOPT). The result is energy-optimal robot motions, gait trajectories and minimum-time maneuvers. Contact makes it a hybrid/contact-implicit problem — an active research frontier.

```python
import numpy as np
from scipy.optimize import minimize
# Minimum-effort move of a unit mass from 0 to 1 in N steps (direct transcription).
N, dt = 20, 0.1
def unpack(z): return z[:N], z[N:2*N+1]          # controls u, positions x (vel implicit)
def cost(z): u, _ = unpack(z); return dt*np.sum(u**2)
def dyn(z):                                       # x_{k+1} = x_k + dt*v, v from double integ.
    u, x = unpack(z); v = np.cumsum(u)*dt
    return np.diff(x) - dt*v[:-1]                 # defect = 0
z0 = np.zeros(3*N+1)
res = minimize(cost, z0, constraints=[{"type": "eq", "fun": dyn},
              {"type": "eq", "fun": lambda z: [unpack(z)[1][0], unpack(z)[1][-1]-1]}])
print("optimal effort:", round(res.fun, 4), "converged:", res.success)
```

```plot
{"title": "Optimizer cost convergence", "xLabel": "iteration", "yLabel": "objective (norm.)", "xRange": [0,12], "yRange": [0,1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "SQP convergence", "color": "#dc2626"}]}
```

**Next:** learning surrogate and hybrid dynamics models.
