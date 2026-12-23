# Current control loops & cascaded control

High-performance drives are built as **cascaded loops**: a fast inner loop nested
inside a slower outer loop. Because torque is set by current, the innermost loop
is almost always a **current (torque) loop**.

```mermaid
flowchart LR
    WREF["ω*"] --> S1(("Σ")) --> SPI[Speed PI]
    SPI -- "i*" --> S2(("Σ")) --> CPI[Current PI]
    CPI -- "v*" --> PWM[PWM inverter] --> M[Motor]
    M -- i --> S2
    M -- ω --> S1
```

The design rule is **bandwidth separation**: each inner loop must be several
times faster than the loop outside it, so the outer loop "sees" the inner loop as
an ideal, instantaneous block.

- **Current loop** (fastest, kHz): a PI regulator drives the voltage reference so
  measured current follows $i^*$. It also enforces the **current limit** that
  protects the switches and motor.
- **Speed loop** (medium): a PI regulator turns speed error into the current
  reference $i^*$.
- **Position loop** (slowest, servos only): turns position error into the speed
  reference.

Cascading gives clean, independent tuning (one loop at a time, inside-out) and
**limit handling for free** — saturating $i^*$ at the speed-loop output directly
bounds torque. It is the backbone structure of every modern field-oriented
drive.

**Next:** the sensors that close these loops.
