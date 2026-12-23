
# Feature selection without leakage

With thousands of genes, reducing to a predictive subset improves
interpretability and generalisation. Three strategies exist: **filter** methods
rank features by a univariate statistic (e.g. t-test, mutual information);
**wrapper** methods (recursive feature elimination) search subsets by model
performance; and **embedded** methods (lasso, tree importance) select during
fitting.

```mermaid
flowchart LR
  GENES["All features"] --> FILTER["Filter: univariate stats"]
  GENES --> WRAP["Wrapper: search with model"]
  GENES --> EMB["Embedded: lasso / tree importance"]
  FILTER --> PANEL["Selected panel"]
  WRAP --> PANEL
  EMB --> PANEL
```

The cardinal sin is **selection leakage**: choosing features using the whole
dataset (including test samples) before cross-validation. This can make pure
noise look highly predictive. Feature selection must sit **inside** the CV loop,
re-run on each training fold. As the number of features screened grows, the
expected best-by-chance correlation rises, so without correction false discovery
is almost guaranteed:

```plot
{"title": "Best chance correlation vs features screened", "xLabel": "features screened (thousands)", "yLabel": "max spurious correlation", "xRange": [0, 20], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+4)", "label": "rises with screening", "color": "#dc2626"}]}
```

Always validate a selected panel on truly independent data.

**Next:** test your command of the core methods.
