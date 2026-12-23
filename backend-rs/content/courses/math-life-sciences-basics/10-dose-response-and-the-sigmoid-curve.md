
# Dose-response and the sigmoid curve

Pharmacology and toxicology summarise the effect of a drug or toxin with a
**dose-response curve**. Plotted against the *logarithm* of dose, the response
is typically **sigmoidal** (S-shaped): little effect at low dose, a steep rise
through a transition region, and a plateau at maximal effect.

The key summary statistic is the **EC50** (or, for inhibition, IC50): the dose
giving 50% of the maximal response. A common model is the **Hill equation**,
$$E = \frac{E_{max}\,[D]^n}{EC_{50}^{\,n} + [D]^n}$$
where the **Hill coefficient** $n$ measures steepness and cooperativity. With
$n = 1$ the curve is a plain hyperbola; with $n > 1$ (positive cooperativity,
as in oxygen binding to haemoglobin) it becomes markedly S-shaped on a linear
axis. The logistic function $\frac{1}{1 + e^{-(x - x_0)}}$ is the same shape and
recurs in growth models and classifiers.

```plot
{"title": "Sigmoid dose-response (EC50 at x = 5)", "xLabel": "log dose", "yLabel": "fraction of max effect", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "logistic dose-response", "color": "#dc2626"}]}
```

**Next:** a short quiz to consolidate the Basics.
