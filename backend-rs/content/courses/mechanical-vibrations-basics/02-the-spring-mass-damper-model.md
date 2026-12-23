
# The spring-mass-damper model

Apply Newton's second law to a mass $m$ on a linear spring $k$ and viscous damper $c$, with displacement $x$ measured from static equilibrium. The spring pulls back with $-kx$, the damper resists with $-c\dot x$, so
$$m\ddot x + c\dot x + k x = F(t).$$
This single equation is the workhorse of vibration theory. With $F=0$ it describes **free** vibration; with $F(t)\neq 0$, **forced** vibration.

Dividing by $m$ exposes two defining parameters:
$$\ddot x + 2\zeta\omega_n\dot x + \omega_n^2 x = F/m,$$
where the **undamped natural frequency** $\omega_n=\sqrt{k/m}$ (rad/s) and the **damping ratio** $\zeta=\dfrac{c}{2\sqrt{km}}$ (dimensionless). Natural frequency in hertz is $f_n=\omega_n/2\pi$, period $T_n=1/f_n$.

Measuring $\omega_n$ from $m$ and $k$ is the first thing any vibration analysis does: it tells you which excitation frequencies are dangerous.

```mermaid
flowchart LR
  F[Force F t] --> S[Sum: m x'' + c x' + k x = F]
  S --> P1[omega_n = sqrt k over m]
  S --> P2[zeta = c over 2 sqrt k m]
```

```python
import numpy as np
m, k, c = 2.0, 800.0, 4.0          # kg, N/m, N.s/m
wn = np.sqrt(k/m)                   # rad/s
zeta = c/(2*np.sqrt(k*m))
print(f"wn={wn:.2f} rad/s, fn={wn/(2*np.pi):.2f} Hz, zeta={zeta:.3f}")
```

**Next:** undamped free vibration and simple harmonic motion.
