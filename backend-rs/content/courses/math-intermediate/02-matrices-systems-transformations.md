# Matrices, systems & transformations

A **matrix** is a grid of numbers that **transforms** vectors: $\vec{y} = A\vec{x}$.
Every rotation, scaling, projection and shear in graphics and robotics is a
matrix.

## A rotation matrix

$$R(\theta) = \begin{bmatrix} \cos\theta & -\sin\theta \\ \sin\theta & \cos\theta \end{bmatrix}.$$

Its **columns are where the basis vectors land**. Spin $\theta$ and watch
$\hat{x}$ and $\hat{y}$ rotate together — exactly what happens to every pixel
when you rotate an image or to a robot arm's frame:

```plot
{"title": "A rotation matrix turns the basis vectors", "equal": true, "xRange": [-1.5, 1.5], "yRange": [-1.5, 1.5], "controls": [{"name": "th", "range": [0, 360], "value": 30, "label": "angle θ (°)"}], "vectors": [{"xExpr": "cos(rad(th))", "yExpr": "sin(rad(th))", "from": [0, 0], "label": "R·x̂", "color": "#dc2626"}, {"xExpr": "-sin(rad(th))", "yExpr": "cos(rad(th))", "from": [0, 0], "label": "R·ŷ", "color": "#16a34a"}]}
```

## A linear map reshapes everything

Apply a diagonal scaling to *every* point on a circle and it becomes an ellipse.
The stretch factors are the matrix's **eigenvalues** — the idea behind PCA, data
whitening and stability analysis:

```plot
{"title": "A linear map sends a circle to an ellipse", "equal": true, "xRange": [-3, 3], "yRange": [-3, 3], "controls": [{"name": "sx", "range": [0.3, 2.5], "value": 2, "label": "scale x"}, {"name": "sy", "range": [0.3, 2.5], "value": 1, "label": "scale y"}], "parametric": [{"x": "cos(s)", "y": "sin(s)", "param": "s", "range": [0, 6.283], "color": "#cbd5e1", "label": "unit circle"}, {"x": "sx*cos(s)", "y": "sy*sin(s)", "param": "s", "range": [0, 6.283], "color": "#2563eb", "label": "image (ellipse)"}]}
```

## Solving systems

$A\vec{x} = \vec{b}$ asks "what input produces this output?" — circuit node
equations, structural loads, balancing chemical reactions, and the least-squares
fit behind linear regression are all this one equation, solved by elimination or
matrix inverse.

**Next:** derivatives in higher dimensions — gradients.
