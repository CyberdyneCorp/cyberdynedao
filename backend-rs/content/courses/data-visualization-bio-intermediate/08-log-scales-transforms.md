
# Log scales & transforms

Biological data span orders of magnitude — gene counts, viral titres,
concentrations — and **multiplicative** processes dominate. On a linear axis the
small values are crushed against the floor; a **logarithmic axis** turns
exponential growth into a straight line and makes *fold-changes* the visual unit,
since equal ratios map to equal distances.

$$y = a\,e^{kt} \;\Longrightarrow\; \log y = \log a + k t$$

So the slope on a semi-log plot *is* the rate constant $k$. For data that
include zeros or negatives (log fold-change, residuals) a plain log fails; use a
**symlog** transform — linear in a small band around zero, logarithmic beyond —
or `log1p`. For proportions and odds, the **logit** transform spreads out values
near 0 and 1.

```plot
{"title": "Exponential decay (first-order)", "xLabel": "Time", "yLabel": "Signal", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "Decay, k=0.5", "color": "#16a34a"}]}
```

Three rules keep log plots honest: label the axis as log and show the original
units in the ticks ($10^0, 10^1, 10^2$); never put a zero baseline on a log
axis (it is at $-\infty$); and remember that a log transform also reshapes the
distribution, often pulling right-skewed data toward symmetry, which is exactly
why statisticians log-transform before testing.

**Next:** test your quantitative skills.
