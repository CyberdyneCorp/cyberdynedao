
# Genetic distances and saturation

The simplest measure of divergence is the **p-distance**: the proportion of
aligned sites that differ. But as time passes, multiple substitutions hit the same
site (a base mutates, then mutates again or reverts). The observed differences
**saturate** and underestimate the true number of substitutions per site.

A **correction** maps observed differences to an estimated true distance under a
substitution model. The **Jukes–Cantor (JC69)** correction, assuming equal base
frequencies and equal rates, is
$$d = -\frac{3}{4}\,\ln\!\left(1 - \frac{4}{3}p\right)$$
where $p$ is the p-distance and $d$ is substitutions per site. As $p \to 0.75$ the
correction blows up — the signal is saturated.

```plot
{"title": "Multiple-hit correction: corrected vs observed distance", "xLabel": "observed p-distance", "yLabel": "corrected distance d", "xRange": [0, 0.7], "yRange": [0, 3], "grid": true, "functions": [{"expr": "-0.75*log(1-(4/3)*x)", "label": "JC69 corrected d", "color": "#2563eb"}, {"expr": "x", "label": "uncorrected (p)", "color": "#dc2626"}]}
```

Richer models add a **transition/transversion** bias (Kimura 2-parameter, K80) or
unequal base frequencies. The corrected pairwise distances fill a **distance
matrix**, the input for fast tree-building methods covered next.

**Next:** building trees directly from a distance matrix.
