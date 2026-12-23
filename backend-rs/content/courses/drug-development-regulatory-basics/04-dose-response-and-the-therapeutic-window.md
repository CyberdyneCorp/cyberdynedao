# Dose, response and the therapeutic window

The central relationship in pharmacology is **dose-response**: as drug
concentration rises, effect rises — but not linearly. Plotted against the
**logarithm of concentration**, response traces a characteristic **sigmoid**
curve that saturates once all targets are engaged.

```plot
{"title": "Dose-response (sigmoid)", "xLabel": "log concentration", "yLabel": "fraction of max effect", "xRange": [0,10], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "response", "color": "#2563eb"}]}
```

Two quantities summarize potency and efficacy. **EC50** (or **IC50** for
inhibition) is the concentration giving **half** the maximal effect — the curve's
midpoint. The **maximal effect** is its plateau. A more potent drug shifts the
curve left (smaller EC50).

Crucially, every drug also has a dose where it becomes toxic. The
**therapeutic window** is the gap between the dose that helps and the dose that
harms, captured by the **therapeutic index** $TI = \frac{TD_{50}}{ED_{50}}$,
the ratio of the toxic dose to the effective dose in 50% of subjects. A wide
window (large $TI$) is safe and forgiving; a narrow one (e.g. warfarin, digoxin)
demands careful monitoring. Picking the right human dose from this balance is a
core goal of early clinical trials.

**Next:** what preclinical studies establish before any human is dosed.
