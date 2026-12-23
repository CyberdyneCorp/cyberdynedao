
# Flow kinematics: streamlines, steady vs unsteady

Two viewpoints describe motion. The **Lagrangian** view follows individual fluid
particles; the **Eulerian** view records the velocity field $\mathbf{u}(x,y,z,t)$
at fixed points in space. Engineering almost always uses the Eulerian field.

A flow is **steady** if $\partial/\partial t = 0$ everywhere; otherwise it is
**unsteady**. It is **uniform** if properties do not vary along the flow
direction. Three curves visualise the field:

- **Streamlines** — tangent to $\mathbf{u}$ at an instant.
- **Pathlines** — the actual trajectory of one particle.
- **Streaklines** — the locus of particles that passed a fixed point.

In steady flow all three coincide.

Acceleration in the Eulerian frame uses the **material derivative**, which adds a
convective term to the local one:

$$\mathbf{a} = \frac{D\mathbf{u}}{Dt} = \frac{\partial \mathbf{u}}{\partial t} + (\mathbf{u}\cdot\nabla)\mathbf{u}.$$

Even in steady flow a particle can accelerate (the convective term) — for
example speeding up through a nozzle.

```plot
{"title": "Speed-up through a converging nozzle (steady, convective accel)", "xLabel": "x along nozzle (m)", "yLabel": "speed u (m/s)", "xRange": [0, 2], "yRange": [0, 12], "grid": true, "functions": [{"expr": "2/(1-0.4*x)", "label": "u(x) as area shrinks", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  K["Flow description"] --> SS["Steady: d/dt = 0"]
  K --> US["Unsteady: time-varying"]
  K --> SL["Streamlines | Pathlines | Streaklines"]
  SL --> EQ["Coincide only in steady flow"]
```

**Next:** put your basics to the test.
