
# RMS torque and thermal sizing

A servo's two torque limits are different. **Peak torque** must exceed the
worst instant of the move (usually during acceleration). But heating depends on
$i^2R$ losses averaged over the *whole cycle*, so the **continuous** limit is
governed by the **root-mean-square torque** over one duty cycle:

$$\tau_\text{rms} = \sqrt{\frac{1}{T}\int_0^T \tau(t)^2\,dt}$$

Sizing rule: choose a motor whose **continuous** rating exceeds $\tau_\text{rms}$
*and* whose **peak** rating exceeds $\tau_\text{peak}$, with margin. A motor can
deliver several times its continuous torque briefly, but only the RMS value
determines steady-state winding temperature.

```python
import numpy as np

# torque trace over one cycle: accel, cruise, decel, dwell
t  = np.linspace(0, 1.0, 1000)
tau = np.piecewise(t,
        [t < 0.2, (t>=0.2)&(t<0.6), (t>=0.6)&(t<0.8), t>=0.8],
        [3.0, 0.5, -3.0, 0.0])              # N*m
tau_rms  = np.sqrt(np.trapezoid(tau**2, t) / (t[-1]-t[0]))
tau_peak = np.abs(tau).max()
print(f"RMS torque = {tau_rms:.2f} N*m, peak = {tau_peak:.2f} N*m")
# select motor: continuous > 1.3*tau_rms, peak > 1.3*tau_peak
```

```plot
{"title": "Torque trace and its RMS level over one cycle", "xLabel": "time (s)", "yLabel": "torque (N*m)", "xRange": [0,1], "yRange": [-3.5,3.5], "grid": true, "functions": [{"expr": "1.46", "label": "RMS level", "color": "#dc2626"}]}
```

Don't forget the duty cycle: a long dwell lowers $\tau_\text{rms}$, letting a
smaller motor do a job whose peak looks intimidating.

**Next:** designing the velocity and current loops.
