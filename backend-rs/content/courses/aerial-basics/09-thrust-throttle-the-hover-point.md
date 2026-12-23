# Thrust, throttle & the hover point

Before flying we need the link between the **command** a controller sends (throttle /
motor speed) and the **thrust** that actually lifts the drone — because that
relationship is **nonlinear**, and ignoring it makes a controller sluggish at one end
and twitchy at the other.

**Thrust grows with the square of rotor speed.** A propeller's lift is, to good
approximation,

$$ T = k_T\, \omega^2 $$

where `ω` is the rotor angular speed and `k_T` lumps together air density, blade
geometry, and diameter. **Doubling the rotor speed quadruples the thrust** — so the
control "feel" changes across the throttle range: near idle a small throttle change
barely moves thrust; near full throttle the same change moves a lot.

```plot
{"title": "Rotor thrust vs throttle — T = k·(throttle)² (drag the constant)", "xLabel": "throttle (0–1)", "yLabel": "thrust (N)", "xRange": [0, 1], "yRange": [0, 40], "controls": [{"name": "k", "label": "thrust const k", "range": [10, 40], "step": 1, "value": 25}], "functions": [{"expr": "k * x * x", "label": "T = k·throttle²", "color": "#2563eb"}]}
```

**The hover throttle.** To hover, total thrust must equal weight, `T = mg`. With four
rotors each carrying a quarter of the weight, the per-rotor hover thrust is `mg/4`, and
the hover throttle sits **wherever the curve crosses mg** — typically around the middle
of the stick (a well-sized drone hovers near **50% throttle**, leaving headroom to
accelerate up *and* the ability to descend by reducing thrust).

**Thrust-to-weight ratio (TWR).** The single most telling agility number:

$$ \text{TWR} = \frac{T_{\max}}{mg} $$

- **TWR ≈ 1** — can barely hold itself up; no climb authority, dangerous.
- **TWR ≈ 2** — typical for stable photography platforms (hover at ~50% throttle).
- **TWR ≈ 4–8+** — racing/acrobatic drones, explosive vertical acceleration.

**Why the nonlinearity matters for control.** A controller that outputs "thrust"
must **invert the curve** — `throttle = √(T/k)` — to send the right command, or
**linearize around the hover point** so its gains behave consistently. Flight stacks
also **battery-compensate**: as the battery sags, the same throttle yields *less*
rotor speed and thrust, so `k_T` effectively drops and the controller must push harder.

The mental model to keep: **command (throttle) and effect (thrust) are related by a
square law, and hover is just the operating point where thrust equals weight.**
Everything the controller does — holding altitude, accelerating, fighting gusts — is a
push *around* that hover point on a curved thrust map. With frames, attitude, dynamics,
mixing, and the thrust map in hand, you have the full kinematic and force picture of a
multirotor; the next course makes it *move* by integrating the equations of motion.
