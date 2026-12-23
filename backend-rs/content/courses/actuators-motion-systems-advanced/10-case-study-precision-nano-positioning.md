
# Case study: precision nano-positioning

A semiconductor wafer stage must position to **nanometers** over millimeters of
travel at high acceleration. No single actuator does both, so a **dual-stage**
design is used: a long-travel coarse actuator (linear motor + ball screw)
carries a short-travel, high-bandwidth **piezoelectric** fine stage.

```mermaid
flowchart LR
    REF[nm reference] --> SUM[error]
    SUM --> COARSE[coarse: linear motor, mm travel]
    SUM --> FINE[fine: piezo, um travel, kHz BW]
    COARSE --> PLANT[stage position]
    FINE --> PLANT
    PLANT --> ENC[interferometer / nm encoder] --> SUM
```

Design choices that make nanometers possible:

- **Interferometric feedback** with sub-nm resolution; the encoder, not the
  motor, sets the achievable accuracy.
- **Piezo fine stage** with kHz bandwidth to reject the residual error the slow
  coarse stage cannot, plus **hysteresis compensation** (Preisach/charge drive).
- **Input shaping + feedforward** so the coarse move settles without exciting
  frame resonances.
- **Air bearings / flexures** to remove friction and stick-slip at the nm scale.

The settling error after a coarse step, with and without the fine stage and
shaping, tells the whole story:

```plot
{"title": "Settling error after a step (dual-stage)", "xLabel": "time (ms)", "yLabel": "error (nm)", "xRange": [0,8], "yRange": [-40,40], "grid": true, "functions": [{"expr": "35*exp(-0.2*x)*cos(3*x)", "label": "coarse only (ringing)", "color": "#dc2626"}, {"expr": "35*exp(-1.5*x)", "label": "with fine stage + shaping", "color": "#16a34a"}]}
```

```python
import numpy as np
# Dual-stage allocation: fine stage handles high-freq error within its stroke
def allocate(err, fine_stroke=5e-6):
    fine   = np.clip(err, -fine_stroke, fine_stroke)
    coarse = err - fine                       # remainder to the slow stage
    return coarse, fine
```

The lesson generalizes: precision comes from the *system* — metrology, mechanics,
trajectory and control co-designed — not from any one heroic component.

**Next:** check your understanding with a short quiz.
