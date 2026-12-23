
# What machine learning is for engineers

Classical engineering builds **mechanistic models** from first principles —
Newton's laws, conservation of energy, constitutive laws like $\sigma = E\varepsilon$.
**Machine learning (ML)** instead *learns a mapping* $y = f(\mathbf{x})$ directly
from measured data, without writing the governing equations by hand. It earns its
place when the physics is unknown, too expensive to evaluate, or noisy — for
example predicting fatigue life from load history, or a turbine's efficiency from
operating conditions.

The two paradigms are complementary. A good engineer uses ML where data is
plentiful and mechanism is murky, and keeps physics where it is cheap and exact.

```mermaid
flowchart LR
  P["Physics: equations from first principles"] --> H["Hybrid model"]
  D["Data: experiments / simulations"] --> ML["ML: learn f(x) from data"]
  ML --> H
  H --> U["Prediction / control / design"]
```

Most engineering ML is **supervised**: we have inputs $\mathbf{x}$ and known
targets $y$, and we fit parameters that minimise prediction error. A typical
training curve falls quickly then flattens:

```plot
{"title": "Training loss vs epochs", "xLabel": "epoch", "yLabel": "loss", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "loss ~ exp(-0.4 epoch)", "color": "#2563eb"}]}
```

**Next:** the supervised learning workflow end to end.
