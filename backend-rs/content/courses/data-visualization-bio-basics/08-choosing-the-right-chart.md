
# Choosing the right chart

Chart choice follows from the **question** and the **variable types**, not from
aesthetics. A compact decision guide:

- **Distribution of one variable** — histogram, density, box or violin plot.
- **Comparison across categories** — bar chart (sorted!) or dot plot.
- **Relationship between two numerics** — scatter plot, add a smoother.
- **Change over time** — line chart.
- **Part-to-whole** — stacked bar; avoid pie charts for more than 2–3 slices.

```mermaid
flowchart LR
  A[Question] --> B{How many variables?}
  B -->|One numeric| C[Histogram / density]
  B -->|Category vs value| D[Bar / dot]
  B -->|Two numerics| E[Scatter]
  B -->|Value vs time| F[Line]
```

Two ideas guide refinement. **Tufte's data-ink ratio** says maximise the
fraction of ink that encodes data; erase chartjunk, heavy gridlines and 3-D
effects. The **lie factor** quantifies distortion as the ratio of the visual
effect's size to the data effect's size; an honest chart has a lie factor near
$1$. The commonest violation is a truncated bar-chart axis, which exaggerates a
small difference. Bars must start at zero; line charts, which encode change via
slope, need not.

```plot
{"title": "Saturating dose response", "xLabel": "Dose (relative)", "yLabel": "Response", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "Response", "color": "#2563eb"}]}
```

**Next:** test your visual intuition.
