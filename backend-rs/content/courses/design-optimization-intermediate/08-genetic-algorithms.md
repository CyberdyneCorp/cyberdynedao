
# Genetic algorithms

A **genetic algorithm (GA)** is a population-based, gradient-free search inspired by
natural selection. It needs only objective values, so it handles black-box
simulations, discrete or mixed variables, and rugged multimodal landscapes where
gradient methods get stuck.

A GA evolves a **population** of candidate designs through repeated cycles:
**evaluate** fitness, **select** the fitter parents (e.g. tournament selection),
**crossover** to recombine their variables into children, and **mutate** to inject
random variation that preserves diversity. Over generations the population drifts
toward good regions of the space.

```mermaid
flowchart LR
  I["Random population"] --> EV["Evaluate fitness f(x)"]
  EV --> SE["Selection"]
  SE --> CX["Crossover"]
  CX --> MU["Mutation"]
  MU --> EV2{"Converged?"}
  EV2 -->|"no"| EV
  EV2 -->|"yes"| B["Best design"]
```

```python
import numpy as np
from scipy.optimize import differential_evolution   # a GA-style global solver

# Rastrigin: highly multimodal, hard for local methods
def rastrigin(x):
    return 10*len(x) + np.sum(x**2 - 10*np.cos(2*np.pi*x))

bounds = [(-5.12, 5.12)] * 2
res = differential_evolution(rastrigin, bounds, seed=0, tol=1e-8)
print(res.x, res.fun)   # finds the global minimum near (0, 0)
```

The best-so-far fitness improves in steps as generations discover better basins —
slower than a gradient march, but robust to multimodality.

```plot
{"title": "GA best-so-far fitness over generations", "xLabel": "generation", "yLabel": "best objective", "xRange": [0, 30], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.15*x)", "label": "best-so-far", "color": "#16a34a"}]}
```

**Next:** a swarm-based alternative — particle swarm optimization.
