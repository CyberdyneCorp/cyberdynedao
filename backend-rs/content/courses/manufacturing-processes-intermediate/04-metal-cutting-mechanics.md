
# Metal cutting mechanics

Orthogonal cutting models the chip as shearing along a thin **shear plane** at
angle $\phi$. From the uncut and chip thicknesses, the **chip thickness ratio**
$r = t_o/t_c \le 1$ gives the shear angle via the rake angle $\alpha$:

$$\tan\phi = \frac{r\cos\alpha}{1 - r\sin\alpha}$$

The cutting force, multiplied by speed, gives the power. The **specific cutting
energy** $u_s$ (energy per unit volume removed) lets you estimate power directly:
$P = u_s \cdot \mathrm{MRR}$.

```python
import numpy as np

t_o, t_c = 0.25e-3, 0.50e-3     # m, uncut and chip thickness
alpha = np.deg2rad(10)          # rake angle
r = t_o / t_c
phi = np.arctan(r * np.cos(alpha) / (1 - r * np.sin(alpha)))
gamma = 1 / np.tan(phi) + np.tan(phi - alpha)   # shear strain
print(f"chip ratio r={r:.2f}  shear angle phi={np.rad2deg(phi):.1f} deg  shear strain={gamma:.2f}")

# Power from specific cutting energy
u_s = 2.5e9          # J/m^3 for steel (~2.5 GPa)
vc = 2.0             # m/s cutting speed
f, d = 0.25e-3, 2e-3 # feed (m), depth (m)
MRR = vc * f * d
print(f"MRR={MRR*1e6:.1f} cm^3/s  power={u_s*MRR/1e3:.2f} kW")
```

A larger (more positive) rake angle raises $\phi$, thins the chip and lowers
force, but weakens the cutting edge. Most cutting energy converts to heat at the
shear plane and the tool-chip rake face, which drives tool wear.

```plot
{"title": "Higher chip ratio means a larger shear angle (alpha=10deg)", "xLabel": "chip thickness ratio r", "yLabel": "shear angle phi (rad)", "xRange": [0.1, 0.95], "yRange": [0, 1.2], "grid": true, "functions": [{"expr": "atan(r*cos(0.1745)/(1 - r*sin(0.1745)))", "label": "phi(r)", "color": "#2563eb"}], "rename": {"r": "x"}}
```

**Next:** how long the tool lasts.
