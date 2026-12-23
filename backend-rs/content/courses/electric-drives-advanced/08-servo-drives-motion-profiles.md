# Servo drives & motion profiles

A **servo drive** is a high-performance drive built for precise **position and
motion** control — robot joints, CNC axes, pick-and-place. It adds an outermost
**position loop** on top of the cascaded speed and current loops, all running at
high bandwidth on a low-inertia PMSM with high-resolution feedback.

```mermaid
flowchart LR
    PREF["θ*"] --> P1(("Σ")) --> PPI[Position P/PI] --> WREF["ω*"]
    WREF --> S1(("Σ")) --> SPI[Speed PI] --> IREF["i_q*"]
    IREF --> C1(("Σ")) --> CPI[Current PI] --> INV[Inverter] --> M[PMSM]
    M -- i --> C1
    M -- ω --> S1
    M -- θ --> P1
```

You do not command a position *step* — that demands infinite acceleration.
Instead the controller follows a planned **motion profile** $\theta^*(t)$ with
limited velocity and acceleration:

- **Trapezoidal velocity** — accelerate at a constant rate, cruise at max speed,
  decelerate. Simple, but the jump in acceleration jerks the mechanism.
- **S-curve** — ramps the acceleration itself (bounded **jerk**), giving smooth,
  low-vibration motion that protects gearboxes and payloads.

**Feedforward** is the servo's secret weapon: the profile's known velocity and
acceleration are injected *directly* as speed and torque references, so the
feedback loops only correct the small residual error. This slashes **following
error** and lets the axis track fast trajectories accurately — the difference
between a sloppy and a crisp servo.

**Next:** put it all together in a design case study.
