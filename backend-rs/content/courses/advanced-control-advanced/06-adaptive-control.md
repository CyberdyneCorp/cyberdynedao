# Adaptive control

Robust control fixes one controller for a known *range* of plants. **Adaptive
control** goes further: it **adjusts the controller online** as it learns the
plant, ideal when parameters are unknown *and slowly changing* — a fuel-burning
aircraft losing mass, a robot picking up an unknown load.

Two classic architectures:

- **Model-Reference Adaptive Control (MRAC).** Specify a **reference model** that
  encodes the desired closed-loop behaviour. An adaptation law (e.g. the **MIT
  rule** or a Lyapunov-based law) tunes the controller gains in real time to drive
  the error between plant and reference model to zero.
- **Self-Tuning Regulator (STR).** Continuously **estimate** the plant parameters
  (recursive least squares) and **redesign** the controller from the fresh
  estimates each step — "estimate, then control", repeatedly.

```mermaid
flowchart LR
  R[reference r] --> RM["reference model"]
  R --> C["controller (tunable gains θ)"]
  C -- u --> P["unknown / changing plant"]
  P -- "y" --> CMP(("compare"))
  RM -- "y_m" --> CMP
  CMP -- "error e" --> ADAPT["adaptation law"]
  ADAPT -- "update θ" --> C
```

Adaptation makes the closed loop **nonlinear and time-varying** even when the
plant is linear, so the hard part is proving the gains converge and the loop stays
stable — almost always done with a **Lyapunov function** (back to the
Intermediate course). The danger is **bursting / parameter drift** when excitation
is poor; robustifying fixes (dead-zones, $\sigma$-modification, projection) tame it.
Modern learning-based and reinforcement-learning controllers are intellectual
descendants of this idea.

**Next:** estimating state optimally under noise — the Kalman filter.
