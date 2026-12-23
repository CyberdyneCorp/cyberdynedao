
# Random seeds & determinism

Any method using randomness — bootstrapping, cross-validation splits, stochastic
gradient descent, MCMC — gives different numbers on each run unless you fix the
**seed** of the pseudo-random number generator (PRNG). A PRNG is deterministic:
the same seed yields the same stream.

```python
import numpy as np
rng = np.random.default_rng(42)   # explicit, reproducible generator
sample = rng.normal(size=1000)
```

Prefer an **explicit generator object** over the global `np.random.seed` — the
global state leaks between modules and is hard to reason about. For full
determinism set every relevant seed (Python `random`, NumPy, and the framework,
e.g. `torch.manual_seed`).

A subtler trap is **parallelism**: results that depend on the order threads
finish are non-deterministic even with a fixed seed. The mismatch between runs
grows with the number of uncontrolled stochastic sources.

```plot
{"title": "Run-to-run variance vs. uncontrolled seeds", "xLabel": "Uncontrolled random sources", "yLabel": "Relative variance between runs", "xRange": [0, 8], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1-exp(-0.5*x)", "label": "variance", "color": "#dc2626"}]}
```

Report the seed(s) alongside results, and confirm a fresh clone with the same
seed reproduces your numbers exactly.

**Next:** test what you've learned.
