
# Fluid properties: density, viscosity, surface tension

**Density** $\rho$ (kg/m$^3$) is mass per unit volume; **specific weight** is
$\gamma = \rho g$ and **specific gravity** is $SG = \rho/\rho_{water}$. Water is
$\approx 1000\,\text{kg/m}^3$, air $\approx 1.2\,\text{kg/m}^3$.

**Viscosity** measures resistance to shear. Newton's law of viscosity:

$$\tau = \mu\,\frac{du}{dy},$$

where $\mu$ is the **dynamic viscosity** (Pa·s). The **kinematic viscosity** is
$\nu = \mu/\rho$ (m$^2$/s). Liquid viscosity falls with temperature; gas
viscosity rises with it (Sutherland's law). Viscosity of water at 20 °C is
about $1.0\times10^{-3}\,\text{Pa·s}$.

```plot
{"title": "Linear (Couette) velocity profile between plates", "xLabel": "u(y) (m/s)", "yLabel": "y/h", "xRange": [0, 1], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x", "label": "u/U = y/h", "color": "#2563eb"}]}
```

**Surface tension** $\sigma$ (N/m) arises from cohesive forces at a liquid
interface. The pressure jump across a curved interface is the **Young-Laplace**
relation; for a spherical droplet of radius $R$,

$$\Delta p = \frac{2\sigma}{R}.$$

Capillary rise in a tube of radius $r$ is $h = 2\sigma\cos\theta/(\rho g r)$.

```python
import numpy as np

mu = 1.0e-3        # Pa.s, water at 20 C
rho = 998.0        # kg/m^3
nu = mu / rho      # kinematic viscosity
U, h = 2.0, 1e-3   # plate speed (m/s), gap (m)
tau = mu * U / h   # wall shear stress, Pa
print(f"nu = {nu:.2e} m^2/s, tau = {tau:.2f} Pa")
```

**Next:** how pressure varies in a fluid at rest — hydrostatics.
