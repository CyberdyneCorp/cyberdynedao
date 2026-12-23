
# Colour done right

Colour is the most abused channel because it is so eye-catching and so easy to
misuse. Match the **colour-scale type to the data**:

- **Sequential** (light to dark of one hue) for ordered magnitudes — e.g. gene
  expression from low to high.
- **Diverging** (two hues meeting at a neutral midpoint) for data with a
  meaningful centre — log fold-change around zero, residuals.
- **Qualitative** (distinct hues, similar lightness) for unordered categories —
  cell types, treatment groups.

The classic **rainbow / jet** colormap fails on every count: it is not
perceptually uniform (equal data steps give unequal perceived steps), it
introduces false boundaries at yellow and cyan, and it is unreadable for the
~8% of men with red–green colour-vision deficiency. Modern perceptually-uniform
maps — **viridis, magma, cividis** — fix this and stay legible in greyscale.

```mermaid
flowchart TB
  A[What is the data?] --> B{Has natural order?}
  B -->|No| C[Qualitative palette]
  B -->|Yes| D{Meaningful midpoint?}
  D -->|No| E[Sequential viridis]
  D -->|Yes| F[Diverging palette]
```

Always check a figure with a colour-blindness simulator, and never encode
information by hue alone — pair it with shape, position or a direct label.

**Next:** choosing the right chart for the question.
