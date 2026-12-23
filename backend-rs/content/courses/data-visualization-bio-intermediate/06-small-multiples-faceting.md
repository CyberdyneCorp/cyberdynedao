
# Small multiples & faceting

Tufte's **small multiples** — a grid of mini-charts that share axes and encoding,
differing only in one conditioning variable — are one of the most powerful tools
in visualisation. Because every panel uses the *same scales*, the eye compares
across panels effortlessly, and the design scales to dozens of categories where a
single overloaded chart with a rainbow legend would collapse.

In the grammar of graphics this is **faceting**: `facet_wrap` lays panels in a
flowing grid, `facet_grid` arranges them by the cross of two variables (rows ×
columns).

```mermaid
flowchart TB
  A[One dataset] --> B[Split by condition]
  B --> C[Panel: tissue A]
  B --> D[Panel: tissue B]
  B --> E[Panel: tissue C]
  C --> F[Shared axes + scale]
  D --> F
  E --> F
```

The non-negotiable rule is **fix the scales**. If each panel auto-scales its
axes, cross-panel comparison becomes a lie — a small bump in one panel can look
identical to a huge peak in another. Use free scales only deliberately, and flag
it in the caption. Order panels meaningfully (by magnitude or biology, not
alphabetically), and keep per-panel chartjunk minimal since it multiplies across
the grid.

**Next:** the transforms biological data demand.
