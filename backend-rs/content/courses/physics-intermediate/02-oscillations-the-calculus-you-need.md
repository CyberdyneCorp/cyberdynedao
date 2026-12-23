# Oscillations & the calculus you need

## Simple harmonic motion

A mass on a spring feels a restoring force $F = -k x$. Newton's law gives a
**differential equation** — an equation relating a function to its derivatives:

$$m\ddot{x} = -k x \;\;\Rightarrow\;\; \ddot{x} + \omega^2 x = 0, \quad \omega = \sqrt{k/m}.$$

Its solution oscillates: $x(t) = A\cos(\omega t + \varphi)$. Dynamics is mostly
the art of writing down such equations (the *equations of motion*) and solving
or simulating them.

```plot
{"title": "Simple harmonic motion", "xLabel": "ω t (rad)", "yLabel": "x(t)", "xRange": [0, 12.566], "functions": [{"expr": "cos(x)", "label": "x = A cos(ω t)"}]}
```

Now make it move. The dot below is the mass on the spring; the curve is its
trace. Use the sliders to change the amplitude $A$ and angular frequency
$\omega$ and press **Play** — bigger $\omega$ means faster oscillation,
bigger $A$ a wider swing.

```plot
{"title": "Mass on a spring", "xLabel": "t (s)", "yLabel": "x", "xRange": [0, 10], "yRange": [-3, 3], "animate": {"param": "t", "range": [0, 10], "label": "time t (s)"}, "controls": [{"name": "A", "range": [0.5, 3], "value": 2, "label": "amplitude A"}, {"name": "w", "range": [0.3, 3], "value": 1.2, "label": "ω (rad/s)"}], "functions": [{"expr": "A*cos(w*x)", "label": "x(t) = A cos(ω t)", "color": "#9ca3af"}], "points": [{"xExpr": "t", "yExpr": "A*cos(w*t)", "label": "mass", "color": "#dc2626", "size": 7}]}
```

## Damping: real oscillators lose energy

A perfect spring would swing forever, but friction and dampers bleed energy, so
the amplitude **decays**: $x(t) = e^{-\zeta t}\cos(\omega t)$. Raise the damping
$\zeta$ and watch it settle faster. This is your **car's suspension**: too little
damping and you bounce for ages after a bump; engineers tune it near *critical*
so one pothole gives a single smooth dip and done.

```plot
{"title": "Damped oscillation: a car's suspension", "xLabel": "time (s)", "yLabel": "displacement", "xRange": [0, 10], "yRange": [-1.2, 1.2], "animate": {"param": "t", "range": [0, 10], "label": "time (s)"}, "controls": [{"name": "z", "range": [0, 1.5], "value": 0.3, "label": "damping ζ"}], "functions": [{"expr": "exp(-z*x)*cos(3*x)", "label": "x(t) = e^(−ζt) cos(ωt)", "color": "#9ca3af"}, {"expr": "exp(-z*x)", "label": "decay envelope", "color": "#cbd5e1"}], "points": [{"xExpr": "t", "yExpr": "exp(-z*t)*cos(3*t)", "label": "mass", "color": "#2563eb", "size": 7}]}
```

## The calculus toolkit

You need three ideas for the rest of the track:

- **Derivative** $\dfrac{df}{dt}$ — rate of change (you've used $\dot{x}$, $\ddot{x}$).
- **Partial derivative** $\dfrac{\partial f}{\partial x}$ — rate of change in
  *one* variable, holding the others fixed. The Lagrangian method is built from
  these.
- **Gradient** $\nabla f = \big(\tfrac{\partial f}{\partial x}, \tfrac{\partial f}{\partial y}, \tfrac{\partial f}{\partial z}\big)$
  — the direction of steepest increase; a force is often $\vec{F} = -\nabla U$.

**Example.** For $U = mgz$, $\;\vec{F} = -\nabla U = (0,0,-mg)$ — gravity, recovered.

**Next:** rotation in 3D, frames, and the Newton–Euler equations.
