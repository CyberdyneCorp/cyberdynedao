
# Poisson's ratio and elastic constants

Stretch a bar axially and it gets *thinner* sideways. **Poisson's ratio**
$\nu$ is the (positive) ratio of lateral contraction to axial extension:

$$\nu = -\frac{\varepsilon_{\text{lateral}}}{\varepsilon_{\text{axial}}}.$$

For most metals $\nu\approx 0.3$; rubber is near $0.5$ (almost
incompressible); cork is near $0$. Thermodynamics limits isotropic materials to
$-1 < \nu < 0.5$.

```plot
{"title": "Lateral strain vs axial strain (nu = 0.3)", "xLabel": "axial strain epsilon_axial (-)", "yLabel": "lateral strain epsilon_lat (-)", "xRange": [0, 0.01], "yRange": [-0.004, 0], "grid": true, "functions": [{"expr": "-0.3*x", "label": "eps_lat = -nu*eps_axial", "color": "#dc2626"}]}
```

For an **isotropic** material only two of the elastic constants are independent.
They are tied together by:

$$G = \frac{E}{2(1+\nu)}, \qquad K = \frac{E}{3(1-2\nu)},$$

where $G$ is the shear modulus and $K$ the bulk modulus. Knowing $E$ and $\nu$
fixes the complete linear-elastic response.

```mermaid
flowchart LR
  E["Young's modulus E"] --> R["Isotropic relations"]
  V["Poisson ratio nu"] --> R
  R --> G["Shear modulus G = E / (2(1+nu))"]
  R --> K["Bulk modulus K = E / (3(1-2nu))"]
```

**Next:** turning these properties into safe designs — factor of safety.
