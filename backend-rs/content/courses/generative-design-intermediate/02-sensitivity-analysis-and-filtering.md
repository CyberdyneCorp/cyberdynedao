
# Sensitivity analysis and filtering

To update densities efficiently, the optimizer needs **sensitivities** — how the
compliance changes if an element gets a little denser, $\partial C / \partial
\rho_e$. For compliance minimization with the **adjoint method** this is cheap and
analytic:

$$\frac{\partial C}{\partial \rho_e} = -p\,\rho_e^{\,p-1}\,(E_0 - E_{\min})\,
\mathbf{u}_e^{\top}\mathbf{k}_0\,\mathbf{u}_e \le 0,$$

where $\mathbf{u}_e$ is the element displacement and $\mathbf{k}_0$ the unit
element stiffness. The sensitivity is always non-positive: adding material never
increases compliance. Adding it where $\mathbf{u}_e^{\top}\mathbf{k}_0\mathbf{u}_e$
(the strain energy) is large helps most.

Raw SIMP suffers from **checkerboarding** and **mesh dependence**. The cure is a
**filter** that smooths densities (or sensitivities) over a radius $r_{\min}$,
weighting neighbours by distance:

$$\hat{s}_e = \frac{\sum_{i\in N_e} w(r_{ei})\,\rho_i\,s_i}{\rho_e\sum_{i\in N_e} w(r_{ei})},
\qquad w(r) = r_{\min} - r.$$

The filter enforces a minimum length scale, so results stop changing once the mesh
is fine enough relative to $r_{\min}$:

```plot
{"title": "Result variation vs mesh refinement (with and without filter)", "xLabel": "mesh refinement level", "yLabel": "design variation between meshes", "xRange": [1, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "with density filter (mesh-independent)", "color": "#16a34a"}, {"expr": "0.6 + 0.04*x", "label": "no filter (mesh-dependent)", "color": "#dc2626"}]}
```

```python
import numpy as np

def sensitivity_filter(rho, dc, coords, rmin):
    # Distance-weighted smoothing of compliance sensitivities (Sigmund filter)
    n = len(rho)
    dcn = np.zeros(n)
    for e in range(n):
        d = np.linalg.norm(coords - coords[e], axis=1)
        w = np.maximum(rmin - d, 0.0)             # linear hat weight
        dcn[e] = (w * rho * dc).sum() / (rho[e] * w.sum() + 1e-12)
    return dcn

coords = np.array([[0,0],[1,0],[2,0],[0,1],[1,1],[2,1]], float)
rho = np.full(6, 0.5); dc = np.array([-3,-1,-2,-2,-4,-1.0])
print(sensitivity_filter(rho, dc, coords, rmin=1.5).round(2))
```

```mermaid
flowchart LR
  FE["FE displacements u_e"] --> SENS["Adjoint sensitivity dC/drho"]
  SENS --> FILT["Density / sensitivity filter (rmin)"]
  FILT --> UPD["Density update step"]
  UPD --> CHECK{"Mesh-independent + no checkerboard?"}
  CHECK -->|"yes"| GOOD["Clean load path"]
```

**Next:** sampling the design space when the engine itself is a black box.
