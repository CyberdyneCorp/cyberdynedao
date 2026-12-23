# Ordinary differential equations (ODEs)

An **ODE** relates a function to its own derivatives. It's the language of
*change*: how a quantity evolves given the rule for its rate.

## First order: dy/dt = k·y

"The rate of change is proportional to the amount" — the most common law in
nature. Its solution is an exponential $y = y_0 e^{kt}$. Slide $k$ from positive
(growth) to negative (decay): bank interest and bacteria for $k>0$; radioactive
decay, a cooling coffee and an RC circuit for $k<0$:

```plot
{"title": "dy/dt = k·y → exponential", "xLabel": "t", "yLabel": "y(t)", "xRange": [0, 4], "yRange": [0, 8], "controls": [{"name": "k", "range": [-1, 1], "value": 0.5, "label": "rate k"}], "functions": [{"expr": "exp(k*x)", "label": "y = y₀ e^(k t)", "color": "#2563eb"}]}
```

## Bounded growth: the logistic equation

Real growth saturates. $\dot y = r\,y(1 - y/K)$ gives the famous **S-curve** —
epidemics, product adoption, and the sigmoid that squashes a neuron's output:

```plot
{"title": "Logistic growth (S-curve): saturation", "xLabel": "t", "yLabel": "population", "xRange": [-6, 6], "yRange": [0, 1.05], "controls": [{"name": "r", "range": [0.5, 3], "value": 1.2, "label": "growth rate r"}], "functions": [{"expr": "1/(1 + exp(-r*x))", "label": "logistic", "color": "#16a34a"}]}
```

## Second order: oscillation & damping

$m\ddot x + c\dot x + k x = 0$ describes a mass-spring, an RLC circuit, a
suspension. The damping $c$ decides whether it rings or settles smoothly — the
same model you met in the Physics track, here as a general ODE:

```plot
{"title": "Damped second-order ODE", "xLabel": "t", "yLabel": "x(t)", "xRange": [0, 10], "yRange": [-1.2, 1.2], "animate": {"param": "t", "range": [0, 10], "label": "time"}, "controls": [{"name": "z", "range": [0, 1.5], "value": 0.3, "label": "damping ζ"}], "functions": [{"expr": "exp(-z*x)*cos(3*x)", "label": "x(t)", "color": "#9ca3af"}], "points": [{"xExpr": "t", "yExpr": "exp(-z*t)*cos(3*t)", "label": "state", "color": "#2563eb", "size": 7}]}
```

**Next:** when the unknown depends on *several* variables — PDEs.
