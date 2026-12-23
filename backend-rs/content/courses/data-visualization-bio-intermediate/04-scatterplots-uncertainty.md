
# Scatterplots & uncertainty

The scatterplot is the workhorse for two numeric variables, but it breaks down
with **overplotting** when thousands of points pile up. Fixes, roughly in order
of data size:

- **Alpha transparency** — lets density show through overlap.
- **Jitter** — small random offsets for discrete or tied values.
- **2-D binning** — hexbin or density contours for very large $n$.

Add a **smoother** to summarise the trend: LOESS for exploratory local fits, or a
fitted model line with its confidence band. Crucially, show **uncertainty**. A
$95\%$ confidence interval communicates precision; error bars must be *labelled*
as SD, SEM or CI, because they differ by roughly $\sqrt n$ and readers routinely
confuse them.

```plot
{"title": "Trend with saturating relationship", "xLabel": "Predictor", "yLabel": "Response", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "LOESS-like fit", "color": "#dc2626"}]}
```

Two cautions. First, never extrapolate a smoother beyond the data range. Second,
remember that a fitted line can hide subgroups — **Simpson's paradox** arises
when an overall trend reverses within strata, which colour-coding or faceting by
the lurking variable will expose.

```mermaid
flowchart LR
  A[Two numerics] --> B{n large?}
  B -->|No| C[Points + alpha]
  B -->|Yes| D[Hexbin / contours]
  C --> E[Add smoother + CI]
  D --> E
```

**Next:** comparing many groups with small multiples.
