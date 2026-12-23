# BLDC & stepper motors: commutation & drive schemes

Two specialised machines dominate small precise drives: the **brushless DC
(BLDC)** motor and the **stepper**. Both are really synchronous magnet motors,
but they are driven and commutated electronically rather than with brushes.

## BLDC: a DC motor turned inside out

A BLDC has magnets on the rotor and windings on the stator, so the **inverter**
does the commutation that brushes used to do - no wearing contacts. It is
**trapezoidal**: the inverter energizes two of three phases at a time in a
**six-step** sequence, switching every 60 electrical degrees based on rotor
position (Hall sensors or back-EMF zero-crossings).

```mermaid
stateDiagram-v2
  [*] --> S1
  S1 --> S2: 60 deg
  S2 --> S3: 60 deg
  S3 --> S4: 60 deg
  S4 --> S5: 60 deg
  S5 --> S6: 60 deg
  S6 --> S1: 60 deg
```

Because two phases conduct, the back-EMF is trapezoidal and torque per step is
nearly flat. Its smoother cousin, the **PMSM**, uses sinusoidal currents and FOC
(Advanced course) for ripple-free torque - the same hardware, fancier control.

```plot
{"title": "BLDC: trapezoidal back-EMF vs PMSM sinusoidal (slide phase advance)", "xLabel": "electrical angle (deg)", "yLabel": "back-EMF (p.u.)", "xRange": [0, 360], "yRange": [-1.3, 1.3], "grid": true, "controls": [{"name": "adv", "range": [0, 60], "value": 0, "label": "phase advance (deg)"}], "functions": [{"expr": "clamp((x + adv - 30)/30, -1, 1) * (((x+adv)%360 < 180)*2 - 1) * 0 + clamp(sin(rad(x+adv))*3, -1, 1)", "label": "trapezoidal", "color": "#dc2626"}, {"expr": "sin(rad(x + adv))", "label": "sinusoidal (PMSM)", "color": "#2563eb"}]}
```

## Stepper: motion in discrete steps

A **stepper** moves a fixed angle per electrical step (commonly 1.8 deg = 200
steps/rev) and holds position with no feedback - **open-loop positioning**. Drive
schemes trade smoothness for simplicity:

| Scheme | Energized | Feel |
|--------|-----------|------|
| **Full step (wave)** | one phase | coarse |
| **Full step (two-phase)** | two phases | more torque |
| **Half step** | alternate 1/2 phases | 2x resolution |
| **Microstepping** | sinusoidal PWM | very smooth, fine resolution |

**Microstepping** drives the two phases with sine and cosine currents, so the
rotor settles between full-step positions - it is literally a slow, open-loop
version of the space-vector idea. The current vector walks around a circle:

```plot
{"title": "Microstepping: phase currents are sine/cosine (slide step angle)", "xLabel": "phase A current", "yLabel": "phase B current", "xRange": [-1.3, 1.3], "yRange": [-1.3, 1.3], "grid": true, "controls": [{"name": "ang", "range": [0, 6.2832], "value": 1.5708, "label": "commanded angle (rad)"}], "parametric": [{"x": "cos(t)", "y": "sin(t)", "range": [0, 6.2832], "label": "current locus", "color": "#94a3b8"}], "points": [{"x": 0, "y": 0, "label": "origin", "color": "#94a3b8", "size": 4}]}
```

```matlab
steps_per_rev = 200; microsteps = 16;
deg_per_micro = 360/(steps_per_rev*microsteps);   % 0.1125 deg
```

```python
steps_per_rev, microsteps = 200, 16
deg_per_micro = 360/(steps_per_rev*microsteps)    # 0.1125 deg
```

> **Real-world insight:** steppers run your **3D printer and CNC** axes (cheap
> open-loop precision); BLDC motors spin **drones, fans, hard drives, e-bikes,
> and power tools** where efficiency and life matter more than holding torque.

**Next:** where the energy is lost - losses, efficiency & heat.
