
# What dynamics studies

Statics asks when forces balance so nothing accelerates. **Dynamics** asks what happens when they do not: it links forces to *motion*. We split it into **kinematics** (the geometry of motion — position, velocity, acceleration, with no mention of cause) and **kinetics** (the link between forces/moments and the resulting motion through Newton's laws).

A **particle** is a body whose size we ignore: all its mass sits at one point. This is valid when rotation is irrelevant — a thrown ball treated as a point, a car on a long highway. When orientation matters we promote it to a **rigid body** (later courses).

The single most important kinematic fact: velocity is the time derivative of position and acceleration the derivative of velocity,
$$v=\frac{dx}{dt}, \qquad a=\frac{dv}{dt}=\frac{d^2x}{dt^2}.$$
Constant acceleration gives the familiar kinematic equations $v=v_0+at$ and $x=x_0+v_0 t+\tfrac12 a t^2$.

```mermaid
flowchart LR
  A[Mechanics] --> B[Statics: sum F = 0]
  A --> C[Dynamics]
  C --> D[Kinematics: x, v, a]
  C --> E[Kinetics: F = ma]
```

```plot
{"title": "Constant-acceleration position", "xLabel": "t (s)", "yLabel": "x (m)", "xRange": [0,5], "yRange": [0,40], "grid": true, "functions": [{"expr": "2*x + 0.5*3*x^2", "label": "x = v0 t + 1/2 a t^2", "color": "#2563eb"}]}
```

**Next:** describing straight-line motion precisely.
