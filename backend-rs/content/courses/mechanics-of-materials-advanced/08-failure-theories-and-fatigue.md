
# Failure theories and fatigue

Under combined stress, when does a material fail? **Yield criteria** map a 3D
stress state to a single equivalent stress compared with $\sigma_y$:

- **von Mises (distortion-energy)** — best for ductile metals:
  $$\sigma_v = \sqrt{\sigma_1^2 - \sigma_1\sigma_2 + \sigma_2^2}\;\le\;\sigma_y.$$
- **Tresca (maximum shear)** — conservative:
  $\tau_{\max}=(\sigma_1-\sigma_3)/2 \le \sigma_y/2$.
- **Maximum normal stress (Rankine)** — for brittle materials.

Even below yield, repeated loading causes **fatigue**. The **S-N curve** plots
stress amplitude against cycles to failure $N_f$ (log scale); steels show an
**endurance limit** below which life is effectively infinite:

```plot
{"title": "S-N (Wohler) curve: stress amplitude vs log cycles", "xLabel": "log10(cycles to failure)", "yLabel": "stress amplitude (MPa)", "xRange": [3, 8], "yRange": [100, 400], "grid": true, "functions": [{"expr": "550 - 60*x", "label": "finite-life region", "color": "#dc2626"}, {"expr": "180", "label": "endurance limit", "color": "#16a34a"}]}
```

```python
import numpy as np

# Basquin finite-life: S = sigma_f' * (2 Nf)^b
sigma_f, b = 900.0, -0.085
Nf = np.array([1e4, 1e5, 1e6])
S = sigma_f*(2*Nf)**b
for n, s in zip(Nf, S):
    print(f"Nf = {n:.0e} cycles -> amplitude {s:.0f} MPa")
```

Mean stress (Goodman/Gerber), stress concentrations and surface finish strongly
reduce fatigue life — most service failures are fatigue, not static overload.

**Next:** solving real geometries numerically — FEM and optimization.
