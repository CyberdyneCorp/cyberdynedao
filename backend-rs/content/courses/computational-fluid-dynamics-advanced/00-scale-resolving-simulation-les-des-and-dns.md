
# Scale-resolving simulation: LES, DES and DNS

RANS models the entire turbulence spectrum; **scale-resolving** methods resolve
part or all of it for higher fidelity. The **Kolmogorov cascade** carries energy
from large eddies to the dissipative microscale $\eta=(\nu^3/\varepsilon)^{1/4}$.

- **DNS** — resolve every scale down to $\eta$. Grid count scales as
  $\sim\mathrm{Re}^{9/4}$ and steps as $\mathrm{Re}^{3/4}$ — research-only.
- **LES** — resolve the large, energy-bearing eddies; model the subgrid scales
  with an **SGS** model (Smagorinsky, WALE, dynamic). Cost dominated by the wall
  layer, so wall-modelled LES (WMLES) is an active field.
- **DES / hybrid RANS-LES** — RANS in attached boundary layers, LES in separated
  regions. Pragmatic for high-Re external aerodynamics.

LES needs a **filter width** $\Delta$ tied to cell size and typically resolves
$\ge 80\%$ of turbulent kinetic energy to be credible.

```mermaid
flowchart TB
  SP["Turbulent energy spectrum"] --> R["RANS: model all scales"]
  SP --> L["LES: resolve large, model subgrid"]
  SP --> D["DNS: resolve all to eta"]
  L --> H["DES/hybrid: RANS wall + LES bulk"]
```

```plot
{"title": "Energy spectrum E(k): inertial -5/3 cascade", "xLabel": "log10(wavenumber k)", "yLabel": "log10 E(k)", "xRange": [0, 4], "yRange": [-8, 0], "grid": true, "functions": [{"expr": "-1.667*x", "label": "E(k) ~ k^(-5/3)", "color": "#2563eb"}]}
```

```python
import numpy as np

# DNS vs LES grid scaling (order of magnitude)
for Re in (1e4, 1e5, 1e6):
    N_dns = Re**2.25
    N_les = Re**1.8              # roughly, wall-resolved LES
    print(f"Re={Re:.0e}: DNS~{N_dns:.1e}, LES~{N_les:.1e} cells")
```

**Next:** trusting the result — verification and validation.
