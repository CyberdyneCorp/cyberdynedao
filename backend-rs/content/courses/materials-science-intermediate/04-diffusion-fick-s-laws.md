
# Diffusion & Fick's laws

**Diffusion** is the net migration of atoms down a concentration gradient — the
engine behind doping, carburising, sintering and phase transformations.

**Fick's first law** (steady state): flux is proportional to the gradient,
$$J = -D\,\frac{dC}{dx}.$$

**Fick's second law** (transient) governs how concentration evolves in time,
$$\frac{\partial C}{\partial t} = D\,\frac{\partial^2 C}{\partial x^2}.$$

The diffusion coefficient $D$ is fiercely **temperature-dependent** via an
Arrhenius law,
$$D = D_0\,\exp\!\left(-\frac{Q_d}{RT}\right),$$
so a modest temperature rise can speed diffusion by orders of magnitude. Plotting
$\ln D$ vs $1/T$ gives a straight line of slope $-Q_d/R$:

```plot
{"title": "Arrhenius: ln D vs 1000/T (straight line, slope = -Q/R)", "xLabel": "1000/T (1/K)", "yLabel": "ln D", "xRange": [0.7, 2.0], "yRange": [-40, -10], "grid": true, "functions": [{"expr": "-2 - 18*x", "label": "ln D = ln D0 - (Q/R)(1/T)", "color": "#dc2626"}]}
```

For a semi-infinite solid with fixed surface composition (carburising steel) the
solution is the **error function**:
$$\frac{C(x,t)-C_0}{C_s-C_0} = 1 - \mathrm{erf}\!\left(\frac{x}{2\sqrt{Dt}}\right).$$

```python
import numpy as np
from scipy.special import erf
D, t = 1.6e-11, 3600*10        # m^2/s at 950C, 10 h carburise
Cs, C0 = 1.0, 0.2              # wt% C surface / core
x = np.linspace(0, 2e-3, 6)
C = C0 + (Cs - C0) * (1 - erf(x / (2*np.sqrt(D*t))))
for xi, Ci in zip(x*1e3, C):
    print(f"depth {xi:4.1f} mm  ->  C = {Ci:.3f} wt%")
```

The case depth scales as $\sqrt{Dt}$ — quadrupling time only doubles depth.

**Next:** the maps that tell us which phases exist — phase diagrams.
