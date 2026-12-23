# Vectors & linear algebra

A **vector** is a list of numbers with direction and magnitude:
$\vec{u} = (u_1, u_2, \dots)$. It's a point in space, a force, an RGB colour, a
row of features fed to a model — all the same object.

## Adding vectors

Vectors add tip-to-tail: $\vec{u} + \vec{v}$ closes the triangle. Rotate
$\vec{v}$ and watch the sum move — this is how displacements, velocities and
forces combine:

```plot
{"title": "Vector addition: u + v", "equal": true, "xRange": [-1, 5], "yRange": [-1, 4], "controls": [{"name": "ang", "range": [0, 180], "value": 60, "label": "direction of v (°)"}], "vectors": [{"x": 3, "y": 0, "from": [0, 0], "label": "u", "color": "#2563eb"}, {"xExpr": "2*cos(rad(ang))", "yExpr": "2*sin(rad(ang))", "from": [3, 0], "label": "v", "color": "#16a34a"}, {"xExpr": "3 + 2*cos(rad(ang))", "yExpr": "2*sin(rad(ang))", "from": [0, 0], "label": "u + v", "color": "#dc2626"}]}
```

## Dot product

$\vec{u}\cdot\vec{v} = \sum u_i v_i = |\vec u|\,|\vec v|\cos\theta$ measures
**alignment**. It powers similarity search, projections, and the "how much of
this direction?" question — a single dot product is the core of a neural network
neuron and of cosine similarity in search engines.

**Next:** matrices — vectors transformed in bulk.
