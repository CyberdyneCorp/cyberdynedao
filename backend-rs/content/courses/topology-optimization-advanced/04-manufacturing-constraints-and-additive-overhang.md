
# Manufacturing constraints and additive overhang

An optimal layout is useless if it cannot be made. Topology optimization now bakes
**manufacturing constraints** directly into the formulation:

- **Minimum / maximum length scale** via filter + robust (eroded/dilated)
  projection — controls thin members and channel widths.
- **Casting / moulding**: no enclosed voids, plus a draw-direction constraint so
  the part can be extracted from the mould.
- **Additive manufacturing (AM) overhang**: self-supporting designs whose
  down-facing surfaces stay above a critical angle (typically $45^\circ$) so they
  print without sacrificial supports.

The AM overhang filter checks each element against the ones below it: material is
only allowed if it is sufficiently supported.

```plot
{"title": "Need for support vs overhang angle", "xLabel": "overhang angle (deg from horizontal)", "yLabel": "support requirement", "xRange": [0, 90], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1 + exp(0.3*(x - 45)))", "label": "drops past 45 deg", "color": "#16a34a"}]}
```

```python
import numpy as np

def overhang_ok(rho, min_support=0.3):
    # bottom-up: an element may be solid only if supported below
    ok = np.zeros_like(rho)
    ok[0] = rho[0]
    for j in range(1, rho.shape[0]):
        support = np.maximum.reduce([rho[j-1]])  # simplified support region
        ok[j] = np.where(support >= min_support, rho[j], 0.0)
    return ok
```

```mermaid
flowchart LR
  L["Layout"] --> LS["Length-scale (filter+robust)"]
  LS --> DR["Casting: draw direction, no voids"]
  DR --> OV["AM: 45-deg self-support"]
  OV --> M["Manufacturable part"]
```

**Next:** large-scale 3D and multiphysics problems.
