
# Learning and optimization in mechatronics

Classical control needs a model; modern mechatronics increasingly **learns** or **optimizes** behaviour. Three workhorses:

- **Model Predictive Control (MPC)** solves, every sample, a finite-horizon optimization $\min_u \sum_k \|x_k-x_{ref}\|_Q^2+\|u_k\|_R^2$ subject to the model and to hard constraints (torque limits, joint limits) — its killer feature.
- **Reinforcement learning (RL)** learns a policy by trial-and-error reward, useful when the dynamics are hard to model (contact, friction); trained in a digital twin, then transferred (sim-to-real).
- **Parameter optimization / auto-tuning** fits gains or model parameters by minimising a cost, e.g. gradient descent or evolutionary search on settling time and overshoot.

All three are **optimization at heart**, and a well-posed cost converges smoothly.

```plot
{"title": "Auto-tuning cost converging over iterations", "xLabel": "iteration", "yLabel": "cost J", "xRange": [0,12], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "J(theta) decreasing", "color": "#16a34a"}]}
```

```python
import numpy as np
# Gradient-descent auto-tune of a scalar gain minimising a convex cost
def cost(k):  return (k - 2.5)**2 + 0.1      # minimum at k=2.5
def grad(k):  return 2*(k - 2.5)
k, lr = 0.0, 0.2
for _ in range(20):
    k -= lr*grad(k)
print(f"tuned gain k = {k:.3f} (target 2.5), cost {cost(k):.3f}")
```

**Next:** integrating everything into one design project.
