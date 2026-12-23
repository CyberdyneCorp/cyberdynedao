
# The grammar of graphics

Wilkinson's *grammar of graphics* — implemented in ggplot2, Vega-Lite and
plotnine — decomposes any statistical chart into composable layers rather than
naming chart "types". The core idea: a chart is a set of **marks** (geometric
objects: points, lines, bars, areas) whose **aesthetics** are bound to data
columns through **scales**.

The essential pieces are:

- **Data** — a tidy table, one row per observation.
- **Mapping (aesthetics)** — which column drives $x$, $y$, colour, size, shape.
- **Geometry** — the mark that draws the encoded value.
- **Scale** — the function from data values to pixels, colours or sizes.
- **Facet / coordinate / theme** — splitting, projecting and styling.

```mermaid
flowchart LR
  A[Tidy data] --> B[Aesthetic mapping]
  B --> C[Scale]
  C --> D[Geometry / mark]
  D --> E[Facet + coord + theme]
  E --> F[Rendered chart]
```

Because the layers are orthogonal, you can swap a bar geometry for a point
geometry without touching the mapping, or add a smoothing layer on top of raw
points. This compositional view is why "what chart should I use?" is better
phrased as "which variable goes on which channel, drawn with which mark?".

**Next:** how well each visual channel is actually perceived.
