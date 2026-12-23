# Graphs & transforming functions

A graph turns a formula into a picture. Four knobs reshape almost any curve:
**amplitude** (vertical stretch), **frequency** (horizontal squeeze),
**phase** (horizontal shift), and **offset** (vertical shift).

$$y = A\,\sin(\omega x + \varphi) + c.$$

Drag each one and watch the wave respond — this single family models AC voltage,
audio tones, vibrations and seasonal trends:

```plot
{"title": "Transform a wave: A·sin(ωx + φ) + c", "xLabel": "x", "yLabel": "y", "xRange": [-6.283, 6.283], "yRange": [-4, 4], "controls": [{"name": "A", "range": [0.2, 3], "value": 1.5, "label": "amplitude A"}, {"name": "w", "range": [0.3, 3], "value": 1, "label": "frequency ω"}, {"name": "p", "range": [-3.14, 3.14], "value": 0, "label": "phase φ"}, {"name": "c", "range": [-2, 2], "value": 0, "label": "offset c"}], "functions": [{"expr": "A*sin(w*x + p) + c", "label": "y", "color": "#2563eb"}]}
```

## Roots & intersections

Where a curve crosses $y=0$ are its **roots** (solutions); where two curves meet
is where their equations are equal — exactly what a solver, a break-even
analysis, or a physics collision check computes.

```plot
{"title": "Roots and an intersection", "xLabel": "x", "yLabel": "y", "xRange": [-3, 3], "yRange": [-4, 6], "functions": [{"expr": "x^2 - 2", "label": "f(x) = x² − 2", "color": "#2563eb"}, {"expr": "x", "label": "g(x) = x", "color": "#16a34a"}], "points": [{"x": 2, "y": 2, "label": "f = g", "color": "#dc2626", "size": 7}, {"x": -1, "y": -1, "color": "#dc2626", "size": 7}]}
```

**Next:** how fast a curve changes — the derivative.
