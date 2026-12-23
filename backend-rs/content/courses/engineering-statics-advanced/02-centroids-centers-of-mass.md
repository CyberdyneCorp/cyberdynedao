
# Centroids & centers of mass

The **centroid** is the geometric center of an area; the **center of mass** is
where the weight of a body effectively acts. For a composite area built from
simple shapes,

$$\bar{x} = \frac{\sum A_i\,\bar{x}_i}{\sum A_i}, \qquad
\bar{y} = \frac{\sum A_i\,\bar{y}_i}{\sum A_i}.$$

Holes are treated as **negative areas**. For a continuous region the sums become
integrals, $\bar{x} = \frac{1}{A}\int x\,dA$. The centroid is essential because
distributed loads and bending stresses are referenced to it.

```mermaid
flowchart LR
  A["Split into simple shapes"] --> B["Area A_i + local centroid"]
  B --> C["First moments A_i * x_i, A_i * y_i"]
  C --> D["Sum and divide by total area"]
  D --> E["Composite centroid (xbar, ybar)"]
```

A composite-area centroid in a few lines:

```python
import numpy as np

# (area, x_centroid, y_centroid); a hole has negative area
parts = [(200.0, 5.0, 10.0),     # main rectangle
         (50.0, 15.0, 5.0),      # added flange
         (-30.0, 6.0, 8.0)]      # bolt hole
A = np.array([p[0] for p in parts])
x = np.array([p[1] for p in parts])
y = np.array([p[2] for p in parts])
xbar, ybar = (A*x).sum()/A.sum(), (A*y).sum()/A.sum()
print(f"Centroid = ({xbar:.2f}, {ybar:.2f})")
```

For a right triangle of base $b$, the centroid sits at $b/3$ from the vertical
edge — useful as a sanity check on numerical results:

```plot
{"title": "Triangle centroid x vs base length (x = b/3)", "xLabel": "base b (m)", "yLabel": "centroid x (m)", "xRange": [0, 6], "yRange": [0, 2], "grid": true, "functions": [{"expr": "x/3", "label": "xbar = b/3", "color": "#16a34a"}]}
```

**Next:** distributed loads and hydrostatic pressure.
