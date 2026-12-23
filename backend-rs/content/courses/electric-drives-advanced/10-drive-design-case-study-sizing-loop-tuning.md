# Drive design case study: sizing & loop tuning

Design a drive for a horizontal **conveyor**: move a $200\,\text{kg}$ load,
reach $1\,\text{m/s}$ in $0.5\,\text{s}$, then run steadily against friction.

## 1. Sizing the motor

- **Steady torque** covers friction and any constant load.
- **Acceleration torque** comes from inertia: $\tau_{acc} = J_{total}\,
  \dfrac{\Delta\omega}{\Delta t}$, where $J_{total}$ reflects the motor plus
  load inertia through the gearbox ratio (load inertia scales as $1/N^2$).
- **Peak torque** = steady + acceleration; the motor's *peak* rating must cover
  it, and its *continuous (RMS over the cycle)* rating must cover the duty cycle
  so it does not overheat.

Pick the **gear ratio** to match load and motor speeds and to reflect a load
inertia comparable to the motor's (inertia matching ≈ best dynamics), then choose
a motor whose continuous torque ≥ RMS demand with peak headroom.

## 2. Sizing the converter

The inverter current rating follows from peak torque ($i \propto \tau$); the
DC-link voltage sets the top speed before field weakening; and a **brake
resistor** or regen front-end handles deceleration energy.

## 3. Tuning the loops (inside-out)

```plot
{"title": "Tuning the speed loop: gain trades speed vs overshoot", "xLabel": "time (s)", "yLabel": "speed (per-unit)", "xRange": [0, 1.0], "yRange": [0, 1.4], "functions": [{"expr": "1 - exp(-5*x)*(cos(9*x) + 0.56*sin(9*x))", "label": "too much gain (overshoot)", "color": "#dc2626"}, {"expr": "1 - exp(-7*x)*(1 + 7*x)", "label": "well damped", "color": "#2563eb"}, {"expr": "1 - exp(-2.5*x)", "label": "too low (sluggish)", "color": "#94a3b8"}]}
```

1. **Current loop first** — set its bandwidth from the switching frequency
   (typically $f_{sw}/10$ or so); the electrical time constant $L/R$ sets the PI
   gains.
2. **Speed loop next**, several times slower than the current loop, tuned for a
   well-damped response (the blue curve): fast rise, minimal overshoot.
3. **Position loop last** (if a servo), slower still, with velocity/acceleration
   **feedforward** from the motion profile.

Verify against the **thermal duty cycle** (RMS torque over the real motion
profile, not just the peak) and the four-quadrant energy flow during braking.
That closes the loop from physics to a working, well-tuned drive.

**Next:** test what you've learned.
