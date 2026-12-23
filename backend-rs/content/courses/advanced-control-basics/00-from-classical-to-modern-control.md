# From classical to modern control

**Classical control** (PID, root locus, Bode) lives in the frequency domain and
works with a single transfer function $G(s) = \dfrac{Y(s)}{U(s)}$ relating one
input to one output. It is brilliant for single-input single-output (SISO)
problems, but it hides the machinery inside the plant and strains badly when a
system has **many inputs and many outputs** (MIMO) that interact.

**Modern (state-space) control** instead tracks the system's internal **state** —
the minimal set of variables (positions, velocities, currents, temperatures) that,
together with future inputs, fully determine the future. The model is a set of
first-order differential equations in time, not a ratio of polynomials in $s$.

```mermaid
flowchart LR
  subgraph Classical
    U1[U s] --> G[G of s] --> Y1[Y s]
  end
  subgraph Modern
    U2[input u] --> ST[state x: A, B, C, D] --> Y2[output y]
  end
```

Why switch?

- **MIMO is natural.** One compact matrix equation handles any number of inputs
  and outputs and their cross-coupling.
- **Internal visibility.** We can reason about, and place sensors/actuators for,
  states we never directly measure.
- **Time domain & nonlinearity.** The same framework extends to time-varying,
  nonlinear and optimal control — where transfer functions cannot go.
- **It is what computers run.** Observers, LQR, Kalman filters and MPC are all
  state-space algorithms.

This track builds that toolkit from the ground up.

**Next:** writing a system in state-space form.
