
# Why visualise data

A visualisation is a *mapping from data to an image* that lets the visual system
do statistics for us. The classic warning is **Anscombe's quartet**: four
datasets with identical mean, variance, correlation and regression line that look
completely different once plotted. Summary statistics compress; pictures reveal
structure — clusters, outliers, gaps, nonlinearity.

Visualisation serves two distinct goals. **Exploratory** graphics are for *you*,
made fast and disposable to find patterns. **Explanatory** graphics are for a
*reader*, polished to communicate one clear message. Confusing the two produces
cluttered figures that neither explore nor explain.

```mermaid
flowchart LR
  A[Raw data] --> B[Exploratory plots]
  B --> C{Pattern found?}
  C -->|Yes| D[Explanatory figure]
  C -->|No| B
  D --> E[Reader insight]
```

Good figures obey three rules: show the data, minimise non-data ink, and make
comparison easy. A growth curve, for example, only earns its place if the eye can
read the *rate* — the slope — at a glance.

```plot
{"title": "Population growth over time", "xLabel": "Time (h)", "yLabel": "Cells (relative)", "xRange": [0, 10], "yRange": [0, 25], "grid": true, "functions": [{"expr": "exp(0.3*x)", "label": "Exponential phase", "color": "#2563eb"}]}
```

**Next:** the grammar that turns variables into marks.
