# Trajectory generation

You can't just command a target angle — that demands infinite acceleration. A **trajectory** is a smooth time profile $q(t)$ with matched velocity and acceleration at the ends. A **cubic polynomial** meets zero-velocity boundary conditions; normalised over $0\le s\le 1$ it is the smoothstep $q(s) = q_0 + (q_f-q_0)(3s^2 - 2s^3)$.

Its **position** eases in and out, **velocity** is a smooth bump (zero at both ends), and **acceleration** is finite — exactly what keeps a robot from jerking:

```plot
{"title": "Cubic joint trajectory: position, velocity, acceleration", "xLabel": "time s", "yLabel": "value", "xRange": [0, 1], "yRange": [-7, 7], "functions": [{"expr": "3*x^2 - 2*x^3", "label": "position q(s)", "color": "#2563eb"}, {"expr": "6*x - 6*x^2", "label": "velocity", "color": "#16a34a"}, {"expr": "6 - 12*x", "label": "acceleration", "color": "#dc2626"}]}
```

For long moves at a speed limit, a **trapezoidal velocity profile** (accelerate, cruise, decelerate) is common; **quintic** polynomials also match accelerations for extra smoothness. Multi-segment paths through waypoints are stitched with **splines** (see Numerical Methods). The code lab samples a cubic.

**Next:** closing the loop — feedback control.