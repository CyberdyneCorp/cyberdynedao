# Closing the loop with active learning

Synthesis and assays are the bottleneck, so the project should learn the most
from the fewest experiments. **Active learning** closes the DMTA loop: the model
predicts, **proposes** the next batch to test, you run it, retrain, and repeat.

The proposal balances **exploitation** (test the predicted-best) against
**exploration** (test where the model is uncertain). **Bayesian optimization**
formalizes this with an acquisition function over a surrogate that yields a
predictive mean $\mu(x)$ and uncertainty $\sigma(x)$:

$$\alpha_{UCB}(x) = \mu(x) + \kappa\,\sigma(x)$$

```plot
{"title": "Active learning reaches the optimum in fewer experiments", "xLabel": "experiments (x10)", "yLabel": "best found", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-3)))", "label": "active learning", "color": "#16a34a"}, {"expr": "1/(1+exp(-(x-6)))", "label": "random", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  Model --> Acq[Acquisition: balance mu and sigma]
  Acq --> Batch[Select next batch]
  Batch --> Exp[Synthesize + assay]
  Exp --> Data[New labels]
  Data --> Model
```

Each cycle should improve the best candidate with diminishing returns, making
**cost per cycle** the binding constraint — exactly the budget you scoped in the
plan.

**Next:** quantifying how much to trust each prediction.
