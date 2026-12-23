
# Torsion of circular shafts

A circular shaft carrying torque $T$ develops **shear stress** that grows
linearly from zero at the centre to a maximum at the surface. The **torsion
formula** is:

$$\tau = \frac{T\,\rho}{J}, \qquad \tau_{\max} = \frac{T\,r}{J},$$

where $\rho$ is radial position, $r$ the outer radius and $J$ the **polar moment
of inertia** ($J=\pi r^4/2$ for a solid circle, $\frac{\pi}{2}(r_o^4-r_i^4)$ for a
tube). The **angle of twist** over length $L$ is:

$$\phi = \frac{T L}{G J}.$$

```plot
{"title": "Torsional shear stress across the radius (linear)", "xLabel": "radial position rho (mm)", "yLabel": "shear stress tau (MPa)", "xRange": [0, 20], "yRange": [0, 80], "grid": true, "functions": [{"expr": "4*x", "label": "tau = T*rho/J", "color": "#dc2626"}]}
```

Power transmission ties torque to rotational speed: $P = T\omega$, so a shaft
turning at $\omega$ rad/s transmitting power $P$ carries $T = P/\omega$.

```python
import numpy as np

P = 50e3              # W
rpm = 1500
omega = rpm*2*np.pi/60
T = P/omega           # N*m
r = 0.02              # m (solid shaft)
J = np.pi*r**4/2
tau_max = T*r/J/1e6
G = 80e9
phi_per_m = T/(G*J)   # rad/m
print(f"T = {T:.1f} N*m, tau_max = {tau_max:.1f} MPa, twist = {np.degrees(phi_per_m):.3f} deg/m")
```

Hollow shafts are far more efficient: most material near the axis carries little
stress, so a tube gives nearly the same $J$ at much lower weight.

**Next:** how beams carry transverse load — shear and moment diagrams.
