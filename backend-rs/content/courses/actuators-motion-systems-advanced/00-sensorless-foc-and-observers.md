
# Sensorless FOC and observers

**Field-oriented control (FOC)** transforms the three stator currents into a
rotating $d$-$q$ frame where torque ($i_q$) and flux ($i_d$) are controlled
independently, like a DC motor. The transform needs the rotor angle. **Sensorless**
FOC estimates that angle from currents and voltages, eliminating the encoder.

At medium/high speed a **back-EMF observer** works well: the back-EMF
$e = k_e\omega$ carries the angle. A sliding-mode or Luenberger observer
reconstructs it from the motor model:

$$\hat{\dot{x}} = A\hat{x} + Bu + Le_y, \qquad e_y = i - \hat{i}$$

At low/zero speed back-EMF vanishes, so **high-frequency injection** exploiting
magnetic saliency takes over.

```mermaid
flowchart LR
    I[i_abc] --> CLK[Clarke/Park] --> DQ[i_d, i_q]
    DQ --> PI[d-q PI ctrl] --> V[v_d, v_q]
    V --> SVPWM[SVPWM] --> INV[inverter] --> M[PMSM]
    M --> I
    V --> OBS[back-EMF observer] --> TH[theta_hat] --> CLK
```

```python
import numpy as np
# Sliding-mode back-EMF observer (alpha-beta), one step
def smo_step(i_meas, i_hat, v, e_hat, R, L, dt, k=80.0):
    err = i_hat - i_meas
    z = k * np.tanh(err / 0.5)                 # sliding control
    di = (v - R*i_hat - z) / L                 # plant copy
    i_hat = i_hat + di*dt
    e_hat = e_hat + 0.02*(z - e_hat)           # low-pass -> back-EMF est.
    theta = np.arctan2(-e_hat[0], e_hat[1])    # rotor angle from EMF
    return i_hat, e_hat, theta
```

Convergence of the angle estimate determines startup robustness and the lowest
controllable speed — the key spec of any sensorless drive.

**Next:** time-optimal, jerk-limited trajectories.
