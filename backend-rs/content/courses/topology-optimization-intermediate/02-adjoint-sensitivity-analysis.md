
# Adjoint sensitivity analysis

Gradient-based topology optimization needs $\partial c / \partial \rho_e$ for every
element — potentially millions of derivatives. Computing them by finite differences
is hopeless. The **adjoint method** delivers all of them at the cost of essentially
one extra solve. For self-adjoint compliance the result is remarkably simple:

$$\frac{\partial c}{\partial \rho_e}
= -\,p\,\rho_e^{\,p-1}(E_0 - E_{\min})\,\mathbf{u}_e^\top \mathbf{k}_0\,\mathbf{u}_e.$$

The sensitivity is **always negative** (adding material lowers compliance) and is
largest where the element stores the most strain energy — exactly where material
matters most. Because compliance is self-adjoint, the adjoint vector equals
$-\mathbf{u}$ and no second linear solve is needed at all.

```python
import numpy as np

def dc_drho(rho, ue_all, KE, p, Emin, E0):
    # ue_all[e] is the element displacement vector for element e
    dc = np.empty(len(rho))
    for e, ue in enumerate(ue_all):
        dc[e] = -p * rho[e]**(p-1) * (E0 - Emin) * (ue @ KE @ ue)
    return dc
```

```plot
{"title": "Sensitivity magnitude vs density (p=3)", "xLabel": "density rho_e", "yLabel": "|dc/drho| (per unit strain energy)", "xRange": [0, 1], "yRange": [0, 3], "grid": true, "functions": [{"expr": "3*x^2", "label": "p rho^(p-1)", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  U["Solve K u = F"] --> SE["Element strain energy ue^T k0 ue"]
  SE --> DC["dc/drho = -p rho^(p-1) (E0-Emin) * SE"]
  DC --> UP["Feed to update scheme"]
```

**Next:** filtering the sensitivities and densities.
