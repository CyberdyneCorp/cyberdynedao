# Bootstrap & the bias-variance trade-off

## The bootstrap

When a formula for the standard error is hard, **resample the data itself**: draw
many samples *with replacement* from your sample, recompute the statistic each
time, and use the spread of those values as the standard error / confidence
interval. It's astonishingly general — and the code lab builds one.

## Bias vs variance

Every fitted model balances two errors. A too-simple model **underfits** (high
**bias**); a too-complex one **overfits** the noise (high **variance**). Total
error is their sum — a U-curve with a sweet spot:

```plot
{"title": "Bias-variance trade-off: total error is U-shaped", "xLabel": "model complexity", "yLabel": "error", "xRange": [0.3, 6], "yRange": [0, 4], "functions": [{"expr": "1/x", "label": "bias² (falls)", "color": "#94a3b8"}, {"expr": "0.18*x", "label": "variance (rises)", "color": "#cbd5e1"}, {"expr": "1/x + 0.18*x", "label": "total error", "color": "#2563eb"}]}
```

**Cross-validation** estimates that total error honestly (train on part, test on
the rest) and is how you pick the sweet spot. This trade-off is the central
tension of all machine learning.

**Next:** run a bootstrap in code.
