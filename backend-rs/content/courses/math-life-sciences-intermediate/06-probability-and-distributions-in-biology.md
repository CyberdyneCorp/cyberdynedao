
# Probability and distributions in biology

Biological measurements are noisy, so we model them with **probability
distributions**. A distribution assigns probabilities to outcomes; its **mean**
$\mu$ is the long-run average and its **variance** $\sigma^2$ the spread.

Three distributions cover most cases. The **binomial** counts successes in $n$
independent yes/no trials (e.g. number of seeds that germinate) with mean $np$.
The **Poisson** models counts of rare independent events in a fixed window
(mutations per genome, colonies per plate, spikes per second); its mean equals
its variance, $\lambda$. The **normal** (Gaussian) — the familiar bell curve —
describes continuous traits like height or blood pressure and arises naturally
whenever many small effects add up (the **Central Limit Theorem**).

Knowing the right distribution matters: count data are better analysed with
Poisson or negative-binomial models than by forcing them into a normal
framework, and this choice drives which statistical test or regression you use.

```plot
{"title": "Normal (Gaussian) density, mean 0", "xLabel": "value", "yLabel": "probability density", "xRange": [-4, 4], "yRange": [0, 0.45], "grid": true, "functions": [{"expr": "exp(-x^2/2)/sqrt(6.283)", "label": "standard normal N(0,1)", "color": "#2563eb"}]}
```

**Next:** fitting models to data with regression.
