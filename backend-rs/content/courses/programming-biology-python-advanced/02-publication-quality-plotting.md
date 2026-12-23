
# Publication-quality plotting

Figures are how science is communicated. **Matplotlib** is the foundation;
**seaborn** adds statistical defaults; both produce vector output (PDF/SVG) for
journals.

```python
import matplotlib.pyplot as plt
import seaborn as sns

fig, ax = plt.subplots(figsize=(4, 3))
ax.scatter(log_fc, -np.log10(pvalue), s=8)
ax.set_xlabel("log2 fold change")
ax.set_ylabel("-log10 p-value")
ax.axhline(-np.log10(0.05), ls="--", color="grey")
fig.savefig("volcano.pdf", bbox_inches="tight", dpi=300)
```

That is a **volcano plot** — effect size against significance — the standard
summary of a differential-expression experiment.

```mermaid
flowchart LR
  A[results table] --> B[choose encoding]
  B --> C[matplotlib axes]
  C --> D[labels, scale, legend]
  D --> E[savefig PDF/SVG 300 dpi]
```

A dose-response **sigmoid** is another staple — fit and overlay the curve to read
off the $EC_{50}$:

```plot
{"title": "Dose-response sigmoid", "xLabel": "log dose", "yLabel": "response", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "fitted response", "color": "#2563eb"}]}
```

Good figures follow a few rules: label axes with units, prefer vector formats,
use colourblind-safe palettes, and avoid 3-D effects that distort comparison.
Save the *code* that makes the figure, not just the image — so the figure can be
regenerated when the data updates.

**Next:** making the whole analysis reproducible.
