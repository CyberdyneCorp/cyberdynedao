# Sensorless control & observers

FOC needs the rotor angle $\theta$ for the Park transform. An encoder or resolver
gives it directly, but they cost money, add wiring, and can fail. **Sensorless
control** instead **estimates** rotor position and speed from the currents and
voltages the drive already measures.

## Two regimes, two methods

| Speed | Signal used | Method |
|-------|-------------|--------|
| **Medium/high** | back-EMF | model / observer estimates flux angle |
| **Low / zero** | magnetic saliency | high-frequency signal injection |

At decent speed the **back-EMF** is strong and its phase reveals the rotor angle;
near standstill the back-EMF vanishes, so you inject a small high-frequency probe
and detect the rotor's **saliency** (the d/q inductance difference).

## Observers: a model that corrects itself

An **observer** runs a real-time model of the motor and continuously corrects it
with the measurement error - a feedback loop on the *estimate*. The **Luenberger
observer** and the **sliding-mode observer** estimate the back-EMF (hence angle);
the **Kalman filter** does the same optimally under noise.

```mermaid
flowchart LR
  MEAS["measured v, i"] --> OBS["motor model + correction gain"]
  OBS --> EST["estimated back-EMF / flux"]
  EST --> ANG["theta_hat, speed_hat"]
  ANG --> FOC["FOC (Park uses theta_hat)"]
  OBS -->|error feedback| OBS
```

The estimate converges: start it wrong and the correction term drives the angle
error toward zero with a time constant set by the observer gain. Slide the gain
and watch convergence speed up (too high amplifies noise):

```plot
{"title": "Observer angle-error convergence (slide observer gain)", "xLabel": "time (ms)", "yLabel": "angle error (rad)", "xRange": [0, 20], "yRange": [-0.1, 1.1], "grid": true, "controls": [{"name": "L", "range": [0.2, 3], "value": 1, "label": "observer gain"}], "functions": [{"expr": "exp(-L*x/3)", "label": "estimation error", "color": "#dc2626"}]}
```

A phase-locked loop (PLL) typically extracts a clean angle and speed from the
estimated back-EMF.

```matlab
% sliding-mode style back-EMF estimate (sketch)
ealpha = valpha - R*ialpha - L*dialpha;   % stator-frame back-EMF
ebeta  = vbeta  - R*ibeta  - L*dibeta;
theta_hat = atan2(-ealpha, ebeta);         % rotor angle estimate
```

```python
import numpy as np
ealpha = valpha - R*ialpha - L*dialpha     # stator-frame back-EMF
ebeta  = vbeta  - R*ibeta  - L*dibeta
theta_hat = np.arctan2(-ealpha, ebeta)     # rotor angle estimate
```

> **Real-world insight:** sensorless FOC runs your **washing-machine, fridge, and
> heat-pump compressors** and many drones - removing the encoder cuts cost and a
> failure point. The hard part is always **low/zero speed**, where saliency
> injection earns its keep.

**Next:** running the machine as a generator - regenerative braking.
