
# Multibody simulation and AI-assisted design

Closed-loop and spatial mechanisms are simulated as **constrained multibody
systems**. Assemble the constraint Jacobian $\Phi_q$ and solve the
**index-3 differential-algebraic equations** (DAEs):

$$\begin{bmatrix} M & \Phi_q^{\top} \\ \Phi_q & 0 \end{bmatrix}
\begin{bmatrix} \ddot{q} \\ \lambda \end{bmatrix} =
\begin{bmatrix} Q \\ \gamma \end{bmatrix}$$

where $M$ is the mass matrix, $\lambda$ the Lagrange multipliers (joint reaction
forces), $Q$ applied loads and $\gamma$ the acceleration-level constraint term.
Stabilization (Baumgarte) or projection keeps the position/velocity constraints
satisfied. Flexible links add modal or finite-element coordinates for elastodynamic
effects.

```python
import numpy as np
def mbd_accel(q, qd, M, Phi_q, Q, gamma):
    n = M.shape[0]
    K = np.block([[M, Phi_q.T],
                  [Phi_q, np.zeros((Phi_q.shape[0],)*2)]])
    rhs = np.concatenate([Q, gamma])
    sol = np.linalg.solve(K, rhs)
    return sol[:n], sol[n:]        # accelerations, Lagrange multipliers
```

Tools such as Adams, Simscape Multibody and open-source MBDyn integrate these DAEs.
The current frontier couples them with **AI**: neural-network **surrogates** that
predict peak joint forces in microseconds, **reinforcement-learning** controllers
for legged and parallel robots, and **physics-informed** models that respect the
constraint manifold. Surrogate error typically falls as more training samples are
added:

```plot
{"title": "Surrogate model error vs training samples", "xLabel": "training samples (x100)", "yLabel": "validation error", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "RMSE decay", "color": "#2563eb"}]}
```

These surrogates close the synthesis loop: optimize over thousands of candidate
linkages in seconds, then verify the winner with a full multibody solve.

**Next:** the final assessment on balancing, synthesis and simulation.
