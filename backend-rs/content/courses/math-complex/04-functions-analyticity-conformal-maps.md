# Functions, analyticity & conformal maps

A **complex function** $f(z)$ maps the plane to itself. If it's differentiable in
the complex sense — **analytic (holomorphic)** — it is extraordinarily
well-behaved. Analyticity requires the **Cauchy–Riemann equations**: for
$f = u + iv$,

$$\frac{\partial u}{\partial x} = \frac{\partial v}{\partial y}, \qquad
\frac{\partial u}{\partial y} = -\frac{\partial v}{\partial x}.$$

A consequence: the real and imaginary parts are **harmonic** ($\nabla^2 u = 0$) —
they solve Laplace's equation. So analytic functions describe steady heat,
electrostatic potential and ideal fluid flow. Here is the harmonic surface
$\operatorname{Re}(e^z) = e^x\cos y$ — **rotate it**:

```plot
{"mode": "3d", "title": "A harmonic function: Re(e^z) = eˣ cos y", "xRange": [-2, 1], "yRange": [-3.14, 3.14], "zRange": [-3, 3], "azimuth": 40, "elevation": 25, "zLabel": "Re(e^z)", "surfaces": [{"expr": "exp(x)*cos(y)", "color": "#2563eb"}]}
```

Analytic maps are also **conformal** — they preserve angles. That's why complex
maps morph aerofoil shapes into circles (Joukowski transform) and solve 2D field
problems by reshaping the domain into an easy one.

**Next:** integrating around poles — residues.
