# A/B testing end to end

An **A/B test** is a randomised experiment comparing two variants (a button
colour, a model, a price). Usually we compare **conversion rates** (proportions):

1. Randomly split users into A and B.
2. Measure $\hat p_A$, $\hat p_B$ (e.g. click-through).
3. Test whether the difference is real or just noise.

Each rate has a confidence interval of half-width $\approx 1.96\sqrt{\hat p(1-\hat p)/n}$.
With little data the intervals overlap (inconclusive); as $n$ grows they shrink
and separate (a real winner). The bars are the 95% intervals — increase $n$:

```plot
{"title": "A/B test: 95% intervals separate as data grows", "xLabel": "variant", "yLabel": "conversion rate", "xRange": [0, 3], "yRange": [0, 0.3], "controls": [{"name": "n", "range": [50, 5000], "value": 400, "label": "users per variant"}], "points": [{"x": 1, "y": 0.1, "label": "A: 10%", "color": "#2563eb", "size": 7}, {"x": 2, "y": 0.13, "label": "B: 13%", "color": "#dc2626", "size": 7}], "vectors": [{"x": 1, "yExpr": "0.1 + 1.96*sqrt(0.1*0.9/n)", "fromExpr": ["1", "0.1 - 1.96*sqrt(0.1*0.9/n)"], "color": "#2563eb", "label": "A 95% CI"}, {"x": 2, "yExpr": "0.13 + 1.96*sqrt(0.13*0.87/n)", "fromExpr": ["2", "0.13 - 1.96*sqrt(0.13*0.87/n)"], "color": "#dc2626", "label": "B 95% CI"}]}
```

Watch for pitfalls: **peeking** (stopping early when it looks significant inflates
false positives), too-small samples, and the **multiple-comparisons** trap.

**Next:** test what you've learned.
