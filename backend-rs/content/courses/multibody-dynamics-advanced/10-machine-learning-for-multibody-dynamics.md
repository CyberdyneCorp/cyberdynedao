
# Machine learning for multibody dynamics

High-fidelity multibody runs are expensive, so ML increasingly augments or replaces parts of the pipeline. Three productive patterns:

- **Surrogate / reduced-order models:** train a neural net or Gaussian process to map design parameters to responses (peak loads, ride metrics), then optimize on the cheap surrogate with Bayesian optimization — only validating the best candidates in the full simulator.
- **Physics-informed and structured nets:** **Lagrangian/Hamiltonian Neural Networks** and **Deep Lagrangian Networks** learn the mass matrix and potential so the predicted dynamics *conserve energy* and respect structure, generalizing far better than a black box. **Graph Network Simulators** treat bodies as nodes and joints as edges, learning to roll the system forward.
- **Sim-to-real and residual learning:** learn the *residual* between a fast analytic model and measured data to capture unmodeled friction/compliance — then deploy in model-based control or reinforcement learning, where a fast differentiable simulator is the training environment.

The throughline of the whole track: a good physical model (constraints, EoM, integrators) plus modern computation (recursive algorithms, differentiable simulation, ML) lets you simulate, design and control mechanisms, vehicles and robots end to end.

```python
import numpy as np
# Sketch of a structured (Lagrangian-style) prediction: M(q) from a learned net,
# then accel = M^{-1} (tau - C qd - g). Here a tiny stand-in for the learned M.
def learned_M(q, w):                              # SPD by construction: L L^T
    L = np.array([[w[0], 0.0], [w[1], w[2]]]) * (1 + 0.1*np.cos(q[0]))
    return L @ L.T
def forward(q, qd, tau, w, C=np.zeros(2), g=np.array([0.0, 9.81])):
    return np.linalg.solve(learned_M(q, w), tau - C - g)
print("qddot:", np.round(forward(np.array([0.2, 0.0]), np.zeros(2),
      np.array([1.0, 0.0]), w=np.array([1.0, 0.2, 0.9])), 3))
```

```plot
{"title": "Surrogate speedup: full sim vs learned model", "xLabel": "design evaluations", "yLabel": "cumulative wall time (norm.)", "xRange": [0,50], "yRange": [0,50], "grid": true, "functions": [{"expr": "x", "label": "full multibody sim", "color": "#dc2626"}, {"expr": "0.05*x + 1", "label": "learned surrogate", "color": "#16a34a"}]}
```

**Next:** pair this with the Robotics, Control and Engineering Dynamics tracks.
