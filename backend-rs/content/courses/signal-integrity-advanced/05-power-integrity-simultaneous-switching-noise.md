# Power integrity & simultaneous switching noise

The Intermediate course introduced the PDN; at advanced data rates, **power
integrity (PI)** becomes one of the hardest sign-off problems, and its sharpest
form is **Simultaneous Switching Noise (SSN)**, also called **ground bounce**.

**SSN / ground bounce.** When **many** output drivers switch **at the same instant**
(e.g. a whole bus toggling), they pull a large, fast current spike `ΔI` through the
**inductance** of the shared power/ground path (package leads, vias, bond wires).
By `V = L·dI/dt`, that creates a **voltage glitch** on the chip's internal power and
ground references:

```
many drivers switch → big dI/dt → V = L·(dI/dt) across package/plane inductance
→ the chip's "ground" momentarily bounces → quiet signals glitch, timing shifts
```

Consequences: a "quiet" output can show a false glitch, input thresholds shift,
and timing margins erode — all worsening as buses get wider and edges faster.

Mitigations attack the **L·dI/dt** terms:

- **Reduce inductance L** — more power/ground pins and vias in parallel, on-package
  and on-die decoupling **close** to the switching circuits, low-inductance cap
  mounting. (On-die capacitance is the last line of defense at GHz.)
- **Reduce dI/dt** — **edge-rate control** (slew-limited drivers), and **stagger**
  switching so not everything toggles on the same clock edge.
- **Solid, low-impedance planes** and short return paths.

Advanced PI analysis treats the **PDN impedance vs frequency** profile (the Z_target
curve from before) and hunts for **anti-resonances** — frequency peaks where a
capacitor's inductance resonates with plane/other-cap capacitance, creating an
impedance spike. If a switching harmonic lands on an anti-resonance, ripple
explodes. The cure is a **spread of capacitor values** and good placement to keep
the impedance below target across the whole band.

The advanced view ties PI and SI together through the same physics: **inductance
and return paths**. Clean power needs low-inductance distribution and decoupling;
clean signals need continuous return paths — and SSN is what happens when fast,
correlated currents meet path inductance. Designing the PDN impedance profile is
now as much a part of high-speed sign-off as the channel itself.
