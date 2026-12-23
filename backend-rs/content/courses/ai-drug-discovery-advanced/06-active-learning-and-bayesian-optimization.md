# Active learning and Bayesian optimization

Synthesis and assays are the bottleneck, so the goal is to learn the most from
the fewest experiments. **Active learning** closes a loop: a model predicts,
**proposes** the next batch to test, you run it, retrain, repeat.

The proposal balances **exploitation** (test the predicted-best) and
**exploration** (test where the model is uncertain). **Bayesian optimization**
formalizes this with an acquisition function such as **Expected Improvement**
over a surrogate (often a Gaussian process) that yields a predictive mean
$\mu(x)$ and uncertainty $\sigma(x)$:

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

**Next:** optimizing many objectives at once.
