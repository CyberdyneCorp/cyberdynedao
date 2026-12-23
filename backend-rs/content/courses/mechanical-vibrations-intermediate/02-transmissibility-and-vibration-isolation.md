
# Transmissibility and vibration isolation

Mount a vibrating machine on springs and dampers: how much force reaches the floor? The **force transmissibility** is
$$T_r=\frac{F_{transmitted}}{F_0}=\sqrt{\frac{1+(2\zeta r)^2}{(1-r^2)^2+(2\zeta r)^2}}.$$
The key result: **all curves cross $T_r=1$ at $r=\sqrt 2$**. Isolation ($T_r<1$) happens only for $r>\sqrt 2$, i.e. when the forcing frequency is well above the mount's natural frequency. So you design a *soft* mount (low $\omega_n$) so that the operating speed sits far up the $r>\sqrt2$ region.

A twist: more damping helps near resonance but *worsens* isolation for $r>\sqrt2$. Practical mounts balance the two. The same transmissibility governs **displacement** transmissibility for base-excited systems.

```plot
{"title": "Transmissibility: isolation begins past r=sqrt(2)", "xLabel": "r = omega/omega_n", "yLabel": "T_r", "xRange": [0,4], "yRange": [0,5], "grid": true, "functions": [{"expr": "sqrt((1+(0.1*x)^2)/((1-x^2)^2+(0.1*x)^2))", "label": "zeta=0.05", "color": "#dc2626"}, {"expr": "sqrt((1+(0.6*x)^2)/((1-x^2)^2+(0.6*x)^2))", "label": "zeta=0.3", "color": "#2563eb"}, {"expr": "1", "label": "T_r = 1", "color": "#16a34a"}]}
```

```python
import numpy as np
# size a mount for 80% isolation of a 50 Hz machine
f_drive, target_T = 50.0, 0.20
r = np.sqrt(1/target_T + 1)            # undamped estimate, T = 1/(r^2-1)
fn = f_drive/r
k_over_m = (2*np.pi*fn)**2
print(f"need r={r:.2f}, fn={fn:.1f} Hz, k/m={k_over_m:.0f} (rad/s)^2")
```

**Next:** vibration that enters through the base.
