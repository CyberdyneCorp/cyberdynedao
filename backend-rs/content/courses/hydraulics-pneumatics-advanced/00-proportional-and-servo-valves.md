
# Proportional and servo valves

Beyond on/off switching, **proportional** and **servo valves** meter flow in
proportion to an electrical command, enabling continuous control. A
**proportional valve** uses a **proportional solenoid** whose force is roughly
linear in current; a **servo valve** uses a torque-motor + flapper-nozzle (or jet
pipe) **pilot stage** to position the spool with very high bandwidth and tiny
deadband.

Key performance metrics:

- **Hysteresis / deadband** — proportional valves overlap (1-5 %); servo valves
  are nearly zero-lap, so leak more but track precisely.
- **Rated flow** at a reference drop (usually 35 bar/notch) with the orifice law
  $Q = Q_R\sqrt{\Delta p/\Delta p_R}$.
- **Frequency response** — bandwidth (-3 dB / -90°), often 50-250 Hz.

The valve's own dynamics are commonly modelled as a 2nd-order system relating
spool position to command:

$$\frac{x_v(s)}{u(s)} = \frac{\omega_n^2}{s^2 + 2\zeta\omega_n s + \omega_n^2}.$$

```plot
{"title": "Servo valve frequency response magnitude (2nd order)", "xLabel": "frequency ratio w/wn", "yLabel": "gain |x_v/u|", "xRange": [0, 3], "yRange": [0, 3], "grid": true, "functions": [{"expr": "1/sqrt((1-x^2)^2+(0.2*x)^2)", "label": "zeta = 0.1", "color": "#dc2626"}, {"expr": "1/sqrt((1-x^2)^2+(0.8*x)^2)", "label": "zeta = 0.4", "color": "#2563eb"}]}
```

```python
import numpy as np
wn, zeta = 2*np.pi*120, 0.4     # 120 Hz natural freq
w = np.array([10, 50, 120, 250])*2*np.pi
mag = wn**2/np.sqrt((wn**2-w**2)**2 + (2*zeta*wn*w)**2)
print("gain:", np.round(mag, 3))   # rolls off past ~120 Hz
```

**Next:** the dynamics of the valve-cylinder-load system.
