# Pole placement & state feedback

If the pair $(A, B)$ is controllable, we can place the closed-loop eigenvalues
*anywhere we like*. The tool is **full-state feedback**: feed every state back
through a gain row/matrix $K$,

$$\mathbf{u} = -K\,\mathbf{x},$$

which turns the open-loop dynamics $\dot{\mathbf{x}} = A\mathbf{x} +
B\mathbf{u}$ into

$$\dot{\mathbf{x}} = (A - BK)\,\mathbf{x}.$$

```mermaid
flowchart LR
  R[reference r = 0] --> SUM(("+"))
  SUM -- u --> P["plant: x-dot = A x + B u"]
  P -- x --> Y[output]
  P -- x --> K["-K"]
  K --> SUM
```

Now we choose $K$ so that the eigenvalues of $A - BK$ sit at desired locations
$\{p_1, \dots, p_n\}$ (chosen for a target settling time and damping). For a
controllable single-input system, **Ackermann's formula** gives $K$ in closed
form; numerically we use `place`. Controllability is exactly the condition that
makes *arbitrary* placement possible.

Pushing the poles further left makes the response faster — but at the cost of
larger control effort $u$ and a real chance of actuator saturation. Below, a
second-order response for a "slow" pole choice versus a "fast" one:

```plot
{"title": "Closed-loop step response: pole placement sets speed", "xLabel": "time t", "yLabel": "output y(t)", "xRange": [0, 10], "yRange": [0, 1.4], "functions": [{"expr": "1 - exp(-0.6*x)*(cos(1.0*x) + 0.6*sin(1.0*x))", "label": "slow poles (Re ≈ -0.6)", "color": "#2563eb"}, {"expr": "1 - exp(-1.5*x)*(cos(1.5*x) + sin(1.5*x))", "label": "fast poles (Re ≈ -1.5)", "color": "#dc2626"}], "points": [{"x": 0, "y": 1, "label": "target = 1", "color": "#16a34a", "size": 5}]}
```

The trouble: $\mathbf{u} = -K\mathbf{x}$ assumes we **measure every state**. We
rarely do — which motivates the observer next.

**Next:** estimating the states we cannot measure.
