
# Time integration & the Verlet algorithm

Once forces are known we must advance positions and velocities in time. The
workhorse is the **velocity Verlet** integrator:

$$\mathbf{r}(t+\Delta t) = \mathbf{r}(t) + \mathbf{v}(t)\Delta t + \tfrac{1}{2}\mathbf{a}(t)\Delta t^2,$$
$$\mathbf{v}(t+\Delta t) = \mathbf{v}(t) + \tfrac{1}{2}\big(\mathbf{a}(t)+\mathbf{a}(t+\Delta t)\big)\Delta t.$$

Verlet is popular because it is **symplectic** (it conserves a shadow energy and
shows no long-term energy drift), **time-reversible**, and needs only one force
evaluation per step. The accuracy is $O(\Delta t^2)$ in position.

The step size is bounded by the **fastest motion** — bond vibrations of hydrogen
at $\sim 10$ fs periods force $\Delta t \le 1$–$2$ fs. Constraining bonds with
**SHAKE/LINCS** removes those vibrations and allows larger steps.

Energy error per step grows steeply with the time step, so stability is lost
abruptly past a critical $\Delta t$:

```plot
{"title": "Energy drift vs time step (schematic)", "xLabel": "time step dt (fs)", "yLabel": "relative energy error", "xRange": [0, 5], "yRange": [0, 5], "grid": true, "functions": [{"expr": "0.04*x^3", "label": "error ~ dt^3 per step", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  A["a(t) from forces"] --> R["update r(t+dt)"]
  R --> F2["recompute forces -> a(t+dt)"]
  F2 --> V["update v(t+dt)"]
  V --> A
```

**Next:** how temperature emerges from atomic velocities.
