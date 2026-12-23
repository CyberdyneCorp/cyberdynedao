# Hypothesis testing & p-values

A **hypothesis test** asks whether the data is surprising under a default
assumption.

1. **Null hypothesis** $H_0$ — "nothing is going on" (no effect, no difference).
2. **Alternative** $H_1$ — what you suspect instead.
3. Compute a **test statistic** (e.g. how many standard errors the result is from
   the null).
4. The **p-value** is the probability of a result *at least this extreme* if $H_0$
   were true.

Small p-value → the data is unlikely under $H_0$, so we **reject** it (typically
at $\alpha = 0.05$). Below is the null distribution; slide the observed statistic
outward — as it moves into the tail, the p-value (the area beyond it) shrinks:

```plot
{"title": "Null distribution; the p-value is the tail beyond the statistic", "xLabel": "test statistic z", "yLabel": "density", "xRange": [-4, 4], "yRange": [0, 0.45], "controls": [{"name": "z0", "range": [0, 3.5], "value": 1, "label": "observed statistic z"}], "functions": [{"expr": "exp(-x^2/2)/sqrt(2*pi)", "label": "H₀ distribution", "color": "#2563eb"}], "points": [{"xExpr": "z0", "yExpr": "exp(-z0^2/2)/sqrt(2*pi)", "label": "observed", "color": "#dc2626", "size": 7}, {"x": 1.96, "y": 0, "label": "5% cutoff (z=1.96)", "color": "#16a34a", "size": 6}]}
```

⚠️ A p-value is **not** the probability the null is true, and "not significant"
isn't "no effect". p-hacking and multiple comparisons inflate false positives.

**Next:** the two ways a test can be wrong.
