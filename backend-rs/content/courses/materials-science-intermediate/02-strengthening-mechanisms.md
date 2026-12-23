
# Strengthening mechanisms

If plastic flow is dislocation motion, **strengthening = making dislocations
harder to move**. Four mechanisms dominate, and they superpose:

1. **Grain-size (Hall-Petch).** Grain boundaries block slip. Yield strength rises
   as grains shrink:
   $$\sigma_y = \sigma_0 + \frac{k_y}{\sqrt{d}}.$$
2. **Solid-solution.** Dissolved atoms strain the lattice and pin dislocations
   (Zn in brass).
3. **Strain (work) hardening.** Cold work multiplies dislocations until they
   tangle; flow stress scales as $\sigma \propto \sqrt{\rho}$ (dislocation
   density).
4. **Precipitation/dispersion.** Fine second-phase particles force dislocations
   to bow (Orowan) or cut them (age-hardened Al alloys).

Hall-Petch is strikingly powerful — halving grain size from 100 µm to 25 µm can
add tens of MPa. Sweep grain size $d$ and watch $\sigma_y$ climb as $1/\sqrt{d}$:

```plot
{"title": "Hall-Petch: yield strength vs grain size", "xLabel": "grain size d (micron)", "yLabel": "yield strength sigma_y (MPa)", "xRange": [1, 100], "yRange": [0, 400], "grid": true, "functions": [{"expr": "100 + 600/sqrt(x)", "label": "sigma_y = sigma_0 + k_y / sqrt(d)", "color": "#2563eb"}]}
```

Fitting Hall-Petch constants from data:

```python
import numpy as np
d   = np.array([100., 50., 25., 10., 5.]) * 1e-6      # m
sy  = np.array([170., 190., 220., 290., 370.])         # MPa
x   = 1.0 / np.sqrt(d)
ky, s0 = np.polyfit(x, sy, 1)        # slope = k_y, intercept = sigma_0
print(f"sigma_0 = {s0:.1f} MPa,  k_y = {ky:.3f} MPa*sqrt(m)")
```

Every strengthening route trades against ductility — stronger usually means less
formable, the central tension in alloy design.

**Next:** the mass-transport process behind heat treatment — diffusion.
