
# Sensitivity and density filtering

Two filter variants regularise the problem. The **sensitivity filter** (Sigmund's
original) smooths the *gradients* before the update:

$$\widehat{\frac{\partial c}{\partial \rho_e}}
= \frac{1}{\rho_e \sum_{i} H_{ei}} \sum_{i \in N_e} H_{ei}\,\rho_i\,\frac{\partial c}{\partial \rho_i},$$

with cone weights $H_{ei} = \max(0, r_{\min} - \mathrm{dist}(e,i))$. The **density
filter** instead smooths the *densities* and then differentiates through the filter
by the chain rule — more consistent and easier to extend with projection.

```python
import numpy as np

def build_filter(coords, rmin):
    n = len(coords); H = np.zeros((n, n))
    for e in range(n):
        d = np.linalg.norm(coords - coords[e], axis=1)
        H[e] = np.maximum(0.0, rmin - d)   # cone weights
    Hs = H.sum(axis=1)
    return H, Hs

def density_filter(rho, H, Hs):
    return (H @ rho) / Hs                   # rho-tilde
```

The filter radius $r_{\min}$ sets the minimum feature size; larger $r_{\min}$ gives
thicker, fewer members.

```plot
{"title": "Number of members vs filter radius", "xLabel": "rmin (elements)", "yLabel": "relative member count", "xRange": [1, 6], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/x", "label": "fewer, thicker members", "color": "#16a34a"}]}
```

```mermaid
flowchart LR
  S["Sensitivity filter: smooth dc/drho"] --> A["Less robust, heuristic"]
  D["Density filter: smooth rho"] --> B["Chain-rule consistent, extensible"]
```

**Next:** the optimality criteria and MMA update schemes.
