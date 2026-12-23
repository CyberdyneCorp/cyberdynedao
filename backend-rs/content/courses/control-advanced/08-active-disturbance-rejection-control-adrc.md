# Active Disturbance Rejection Control (ADRC)

Classic design leans on a good model. **ADRC** (Jingqing Han, 1990s-2000s) flips
the philosophy: lump *everything* you don't know - unmodeled dynamics, nonlinear
terms, and external disturbances - into a single **total disturbance** $f$, then
**estimate it in real time and cancel it**.

The trick is an **Extended State Observer (ESO)** that treats $f$ as an extra
state and estimates it alongside the real states:

$$\dot{x} = \dots + b_0 u + f, \qquad \text{ESO estimates } \hat{x}\ \text{and}\ \hat{f}.$$

The control law then cancels the estimated disturbance and applies a simple
(often just PD) law on what's left:

$$u = \frac{u_0 - \hat{f}}{b_0}.$$

```mermaid
flowchart LR
  R["r"] --> PD["PD law -> u0"]
  PD --> COMP(("u = (u0 - fhat)/b0"))
  COMP --> PLANT["Plant (+ unknown f)"]
  PLANT --> ESO["Extended State Observer"]
  ESO -- "xhat" --> PD
  ESO -- "fhat (total disturbance)" --> COMP
```

## Why practitioners reach for ADRC

- **Nearly model-free.** You need only the system **order** and a rough input
  gain $b_0$ - not an accurate transfer function. Huge where modeling is hard.
- **Strong disturbance rejection.** Because it actively estimates and cancels
  $f$, it shrugs off load changes and parameter drift that detune a fixed PID.
- **Few, intuitive knobs.** **Linear ADRC (LADRC)** parameterises everything by
  two bandwidths - controller $\omega_c$ and observer $\omega_o$ (set
  $\omega_o \approx 3\text{-}5\,\omega_c$) - so tuning is fast.

It's now common in **motion control, power electronics, and motor drives**, and
is a pragmatic middle ground between hand-tuned PID and full model-based design.

```python
# Linear ESO (first-order plant), discrete:
# z1 += dt*(z2 + b0*u + beta1*(y - z1))     # estimates output
# z2 += dt*(beta2*(y - z1))                 # estimates total disturbance f
# u = (Kp*(r - z1) - z2)/b0                 # cancel f, then simple control
```

> **Practical insight:** ADRC's robustness comes from the observer bandwidth -
> faster $\omega_o$ rejects disturbances harder but amplifies sensor noise. It's
> the same speed-vs-noise trade-off as everywhere else in control.

**Next:** see ADRC beat a fixed PID on a disturbed plant.
