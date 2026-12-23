# Partial derivatives & the gradient

For a function of several variables, a **partial derivative** $\partial f/\partial x$ is the slope if you change *only* $x$ and hold the rest fixed. Collect all the partials into one vector — the **gradient**:

$$\nabla f = \left(\frac{\partial f}{\partial x}, \frac{\partial f}{\partial y}\right).$$

Two facts make the gradient the star of the whole subject:

1. It **points in the direction of steepest increase** (straight uphill).
2. Its **length is the steepness** there.

On the bowl $f(x,y)=x^2+y^2$, the gradient is $(2x, 2y)$ — pointing outward, away from the minimum, longer as the wall gets steeper:

```plot
{"mode": "3d", "title": "f(x,y) = x² + y² (gradient points uphill)", "xRange": [-3, 3], "yRange": [-3, 3], "zRange": [0, 18], "azimuth": 35, "elevation": 28, "zLabel": "f", "surfaces": [{"expr": "x^2 + y^2", "color": "#2563eb"}]}
```

Seen from above, those gradient arrows look like this:

```plot
{"title": "Source field F = (x, y): arrows point outward (divergence > 0)", "equal": true, "grid": true, "xRange": [-2.4, 2.4], "yRange": [-2.4, 2.4], "vectors": [{"from": [-2.0, -2.0], "x": -2.226, "y": -2.226, "color": "#dc2626"}, {"from": [-2.0, -1.333], "x": -2.266, "y": -1.511, "color": "#dc2626"}, {"from": [-2.0, -0.667], "x": -2.304, "y": -0.768, "color": "#dc2626"}, {"from": [-2.0, 0.0], "x": -2.32, "y": 0.0, "color": "#dc2626"}, {"from": [-2.0, 0.667], "x": -2.304, "y": 0.768, "color": "#dc2626"}, {"from": [-2.0, 1.333], "x": -2.266, "y": 1.511, "color": "#dc2626"}, {"from": [-2.0, 2.0], "x": -2.226, "y": 2.226, "color": "#dc2626"}, {"from": [-1.333, -2.0], "x": -1.511, "y": -2.266, "color": "#dc2626"}, {"from": [-1.333, -1.333], "x": -1.56, "y": -1.56, "color": "#dc2626"}, {"from": [-1.333, -0.667], "x": -1.62, "y": -0.81, "color": "#dc2626"}, {"from": [-1.333, 0.0], "x": -1.653, "y": 0.0, "color": "#dc2626"}, {"from": [-1.333, 0.667], "x": -1.62, "y": 0.81, "color": "#dc2626"}, {"from": [-1.333, 1.333], "x": -1.56, "y": 1.56, "color": "#dc2626"}, {"from": [-1.333, 2.0], "x": -1.511, "y": 2.266, "color": "#dc2626"}, {"from": [-0.667, -2.0], "x": -0.768, "y": -2.304, "color": "#dc2626"}, {"from": [-0.667, -1.333], "x": -0.81, "y": -1.62, "color": "#dc2626"}, {"from": [-0.667, -0.667], "x": -0.893, "y": -0.893, "color": "#dc2626"}, {"from": [-0.667, 0.0], "x": -0.987, "y": 0.0, "color": "#dc2626"}, {"from": [-0.667, 0.667], "x": -0.893, "y": 0.893, "color": "#dc2626"}, {"from": [-0.667, 1.333], "x": -0.81, "y": 1.62, "color": "#dc2626"}, {"from": [-0.667, 2.0], "x": -0.768, "y": 2.304, "color": "#dc2626"}, {"from": [0.0, -2.0], "x": 0.0, "y": -2.32, "color": "#dc2626"}, {"from": [0.0, -1.333], "x": 0.0, "y": -1.653, "color": "#dc2626"}, {"from": [0.0, -0.667], "x": 0.0, "y": -0.987, "color": "#dc2626"}, {"from": [0.0, 0.667], "x": 0.0, "y": 0.987, "color": "#dc2626"}, {"from": [0.0, 1.333], "x": 0.0, "y": 1.653, "color": "#dc2626"}, {"from": [0.0, 2.0], "x": 0.0, "y": 2.32, "color": "#dc2626"}, {"from": [0.667, -2.0], "x": 0.768, "y": -2.304, "color": "#dc2626"}, {"from": [0.667, -1.333], "x": 0.81, "y": -1.62, "color": "#dc2626"}, {"from": [0.667, -0.667], "x": 0.893, "y": -0.893, "color": "#dc2626"}, {"from": [0.667, 0.0], "x": 0.987, "y": 0.0, "color": "#dc2626"}, {"from": [0.667, 0.667], "x": 0.893, "y": 0.893, "color": "#dc2626"}, {"from": [0.667, 1.333], "x": 0.81, "y": 1.62, "color": "#dc2626"}, {"from": [0.667, 2.0], "x": 0.768, "y": 2.304, "color": "#dc2626"}, {"from": [1.333, -2.0], "x": 1.511, "y": -2.266, "color": "#dc2626"}, {"from": [1.333, -1.333], "x": 1.56, "y": -1.56, "color": "#dc2626"}, {"from": [1.333, -0.667], "x": 1.62, "y": -0.81, "color": "#dc2626"}, {"from": [1.333, 0.0], "x": 1.653, "y": 0.0, "color": "#dc2626"}, {"from": [1.333, 0.667], "x": 1.62, "y": 0.81, "color": "#dc2626"}, {"from": [1.333, 1.333], "x": 1.56, "y": 1.56, "color": "#dc2626"}, {"from": [1.333, 2.0], "x": 1.511, "y": 2.266, "color": "#dc2626"}, {"from": [2.0, -2.0], "x": 2.226, "y": -2.226, "color": "#dc2626"}, {"from": [2.0, -1.333], "x": 2.266, "y": -1.511, "color": "#dc2626"}, {"from": [2.0, -0.667], "x": 2.304, "y": -0.768, "color": "#dc2626"}, {"from": [2.0, 0.0], "x": 2.32, "y": 0.0, "color": "#dc2626"}, {"from": [2.0, 0.667], "x": 2.304, "y": 0.768, "color": "#dc2626"}, {"from": [2.0, 1.333], "x": 2.266, "y": 1.511, "color": "#dc2626"}, {"from": [2.0, 2.0], "x": 2.226, "y": 2.226, "color": "#dc2626"}]}
```

The gradient is exactly what optimisation follows (downhill = $-\nabla f$) and what heat flows along — the bridge to the [[backpropagation]] you met in the Optimization course.

**Next:** directional derivatives & level curves.