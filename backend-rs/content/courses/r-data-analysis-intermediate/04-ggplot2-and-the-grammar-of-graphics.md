
# ggplot2 and the grammar of graphics

**ggplot2** builds a plot from layered components: **data**, an **aesthetic
mapping** (`aes`) from variables to visual channels (x, y, colour, size), and one
or more **geoms** (points, lines, bars). You add layers with `+`.

```r
library(ggplot2)
ggplot(cells, aes(x = dose, y = response, colour = group)) +
  geom_point() +
  geom_smooth(method = "lm") +
  scale_x_log10() +
  labs(x = "Dose", y = "Response", title = "Dose-response by group")
```

Key extras: **facets** (`facet_wrap(~ group)`) split one plot into small
multiples; **scales** control axes and colour; **themes** control non-data ink.
Because the mapping is explicit, the same code adapts to new variables by editing
`aes()` alone.

```mermaid
flowchart LR
  A[data] --> B[aes mapping]
  B --> C[geom layer]
  C --> D[scales]
  D --> E[facets]
  E --> F[theme -> figure]
```

A `geom_smooth(method = "lm")` overlays a fitted line; for a Hill-shaped binding
curve you would instead fit a nonlinear model and plot its prediction:

```plot
{"title": "Hill binding curve overlaid on data", "xLabel": "ligand", "yLabel": "occupancy", "xRange": [0,10], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "1/(1+(3/x)^2)", "label": "Hill n=2, K=3", "color": "#16a34a"}]}
```

**Next:** fitting linear models.
