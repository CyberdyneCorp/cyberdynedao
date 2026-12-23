# Matrices as transformations

Multiplying by a matrix **transforms space**: rotate, scale, shear, project,
reflect. **Composing** transformations is just **multiplying** their matrices
(right-to-left), and the **determinant** tells you how areas scale (a determinant
of 0 means space is squashed flat — and the matrix is non-invertible).

Because a matrix is defined by where it sends the basis, it maps the unit circle
to an **ellipse**. Drag the four entries and watch the circle deform — the axes
of the resulting ellipse are the matrix's **singular values** (the heart of the
SVD):

```plot
{"title": "Any 2×2 matrix maps the unit circle to an ellipse", "equal": true, "xRange": [-3, 3], "yRange": [-3, 3], "controls": [{"name": "a", "range": [-2, 2], "value": 1.4, "label": "a"}, {"name": "b", "range": [-2, 2], "value": 0.6, "label": "b"}, {"name": "c", "range": [-2, 2], "value": -0.4, "label": "c"}, {"name": "d", "range": [-2, 2], "value": 1, "label": "d"}], "parametric": [{"x": "cos(s)", "y": "sin(s)", "param": "s", "range": [0, 6.283], "color": "#cbd5e1", "label": "unit circle"}, {"x": "a*cos(s) + b*sin(s)", "y": "c*cos(s) + d*sin(s)", "param": "s", "range": [0, 6.283], "color": "#2563eb", "label": "A · (circle)"}]}
```

A pure **rotation** by $\theta$ is $\begin{bmatrix}\cos\theta & -\sin\theta \\ \sin\theta & \cos\theta\end{bmatrix}$; **scaling** is diagonal; a **shear** is $\begin{bmatrix}1 & k \\ 0 & 1\end{bmatrix}$. This is exactly how 2D/3D graphics, robot kinematics, and computer-vision homographies move points — chain the matrices, transform once.

**Next:** solving linear systems.
