# Basic speed & torque control concepts

How does a controller actually make the motor follow a command? The core idea is
**closed-loop control**: measure the output, compare it to the reference, and act
on the error.

A speed loop in words:

1. **Reference** $\omega^*$ — the desired speed.
2. **Error** $e = \omega^* - \omega$ — reference minus measured speed.
3. **Controller** (typically **PI**) — output $\propto K_p e + K_i\!\int e\,dt$.
4. The output becomes the **torque command**, which the converter realises by
   controlling motor current (since $\tau \propto i$).
5. The new torque changes the speed; loop repeats.

```mermaid
flowchart LR
    REF["ω*"] --> SUM(("Σ"))
    SUM -- error --> PI[PI controller]
    PI -- "τ* (torque cmd)" --> DRV[Converter + motor]
    DRV -- ω --> SENS[Speed sensor]
    SENS -- "−ω" --> SUM
```

Two key concepts:

- **Torque control is inner, speed control is outer.** Because torque responds
  faster than speed, drives nest a fast torque (current) loop inside a slower
  speed loop — the **cascaded** structure you will meet in detail next course.
- **Tuning** the PI gains trades off **response speed** against **overshoot and
  stability**. Too much gain rings or goes unstable; too little is sluggish.

With these basics — blocks, motors, torque-speed matching, converters, four
quadrants and the feedback loop — you have the mental model of every drive.

**Next:** test what you've learned.
