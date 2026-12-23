# Partial differential equations (PDEs)

A **PDE** involves partial derivatives in **several variables** — usually space
*and* time. Three linear PDEs cover an enormous range of engineering.

## The wave equation

$$\frac{\partial^2 u}{\partial t^2} = c^2 \frac{\partial^2 u}{\partial x^2}.$$

Disturbances **travel** at speed $c$ without changing shape — sound, light,
water ripples, signals on a wire, a guitar string. Press **Play** and change the
speed:

```plot
{"title": "Wave equation: a travelling wave", "xLabel": "position x", "yLabel": "u(x, t)", "xRange": [0, 12.566], "yRange": [-1.5, 1.5], "animate": {"param": "t", "range": [0, 12.566], "label": "time t"}, "controls": [{"name": "c", "range": [0.2, 2], "value": 1, "label": "wave speed c"}], "functions": [{"expr": "sin(x - c*t)", "label": "u = sin(x − c t)", "color": "#2563eb"}]}
```

## The heat (diffusion) equation

$$\frac{\partial u}{\partial t} = \alpha \frac{\partial^2 u}{\partial x^2}.$$

Sharp features **smooth out** over time. A hot spot spreads and flattens — the
same math as a Gaussian blur in image processing, smoke dispersing, and option
pricing in finance. Play it:

```plot
{"title": "Heat equation: a hot spot spreading out", "xLabel": "position x", "yLabel": "temperature", "xRange": [-6, 6], "yRange": [0, 1.1], "animate": {"param": "t", "range": [0, 5], "label": "time t"}, "functions": [{"expr": "exp(-x^2 / (1 + 4*t)) / sqrt(1 + 4*t)", "label": "u(x, t)", "color": "#dc2626"}]}
```

## The steady state: shapes & modes

When time settles (Laplace's equation $\nabla^2 u = 0$) or a membrane vibrates,
the solution is a 2D **mode shape**. **Rotate** this drum/plate mode
$u(x,y)=\sin x\,\sin y$ — the basis of FEM simulation, antenna design and the
harmonics of a musical instrument:

```plot
{"mode": "3d", "title": "A 2D mode shape u(x,y) = sin x · sin y", "xRange": [-3.14, 3.14], "yRange": [-3.14, 3.14], "zRange": [-1, 1], "azimuth": 40, "elevation": 30, "zLabel": "u", "surfaces": [{"expr": "sin(x)*sin(y)", "color": "#2563eb"}]}
```

**Next:** discrete math for networks — graphs.
