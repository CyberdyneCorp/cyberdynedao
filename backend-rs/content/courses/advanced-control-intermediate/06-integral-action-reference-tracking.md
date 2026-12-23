# Integral action & reference tracking

Plain state feedback $\mathbf{u} = -K\mathbf{x}$ is a **regulator**: it drives
the state to **zero**. Real systems must follow a non-zero **reference** $r$ — a
target speed, altitude, temperature — and do so with **no steady-state error**
even when the model is imperfect or a constant disturbance is present.

**Naive fix (feedforward).** Pick a reference gain $N$ so $\mathbf{u} = -K\mathbf{x}
+ Nr$ makes the output equal $r$ at steady state. It works *only* if the model is
exact — any plant-gain error or constant disturbance leaves a residual offset.

**Robust fix (integral action).** Augment the state with the **integral of the
tracking error**, $x_i = \int (r - y)\,dt$, and feed it back too:

$$\dot{x}_i = r - y, \qquad \mathbf{u} = -K\mathbf{x} - k_i\,x_i.$$

As long as anything is left uncorrected, $x_i$ keeps accumulating and nudging $u$,
so at equilibrium $\dot x_i = 0$ forces $y = r$ — **exactly**, model errors and
constant disturbances and all. This is the state-space sibling of the integral
term in PID.

```mermaid
flowchart LR
  R[reference r] --> SUM(("+"))
  Y[output y] -- "-" --> SUM
  SUM -- "error e" --> INT["integral: x_i = ∫e dt"]
  INT -- "-k_i x_i" --> U(("+"))
  X["state x"] -- "-K x" --> U
  U -- u --> P["plant"]
  P --> Y
```

You design the augmented gain $[K \;\; k_i]$ by pole placement or LQR on the
**augmented system**. The price is one extra (integrator) pole to place and a
watch for **integrator windup** when the actuator saturates.

**Next:** leaving the linear world.
