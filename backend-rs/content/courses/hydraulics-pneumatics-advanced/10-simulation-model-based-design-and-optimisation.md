
# Simulation, model-based design and optimisation

Modern fluid-power engineering is **model-based**. System simulators
(**Simscape Fluids**, **Simcenter Amesim**, **DSHplus**, Modelica/**HydraulicLib**)
assemble validated component models — pumps, valves, lines, accumulators — and
solve the coupled stiff ODE/DAE for pressures and flows, capturing
compressibility, cavitation and thermal effects before any metal is cut.

Beyond simulating a fixed design we **optimise** it. Component sizes, valve gains
and controller parameters $\boldsymbol{\theta}$ minimise an objective (energy use,
cycle time, overshoot) under constraints. Gradient-free methods (**genetic
algorithms**, **Bayesian optimisation**) suit black-box simulators; surrogate
models and **reinforcement-learning** controllers are emerging for nonlinear,
valve-controlled axes. Convergence of a tuning loop:

```plot
{"title": "Controller-tuning convergence (objective vs iteration)", "xLabel": "optimisation iteration", "yLabel": "cost J (normalised)", "xRange": [0, 12], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "J ~ exp(-0.4 k)", "color": "#16a34a"}]}
```

```python
import numpy as np
# Simulate a 1st-order pressure build-up then tune a gain by descent
def cost(K):
    t = np.linspace(0, 1, 200)
    y = 1 - np.exp(-K*t)           # closed-loop step
    e = np.trapz((1 - y)**2, t)    # ISE following error
    return e + 1e-4*K**2           # + effort penalty

K, lr = 2.0, 50.0
for k in range(8):
    g = (cost(K+1e-3) - cost(K-1e-3))/2e-3   # numeric gradient
    K -= lr*g
    print(f"iter {k}: K={K:.2f}, J={cost(K):.4f}")
```

```mermaid
flowchart LR
  M["Component models"] --> S["System simulation (DAE solver)"]
  S --> O["Objective: energy / time / overshoot"]
  O --> U["Optimiser: GA / BO / RL"]
  U --> M
```

**Next:** finish the track — test your mastery.
