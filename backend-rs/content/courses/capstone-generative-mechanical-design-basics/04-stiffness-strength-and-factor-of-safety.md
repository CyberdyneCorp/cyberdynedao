
# Stiffness, strength and factor of safety

Two properties dominate a structural brief and beginners often conflate them.
**Stiffness** resists *deformation*: a stiff part barely deflects under load.
**Strength** resists *failure*: a strong part does not yield or fracture. A part
can be strong but flexible (a fishing rod) or stiff but brittle (cast iron).

For a linear-elastic material, stress and strain are tied by **Hooke's law**
$\sigma = E\varepsilon$, where $E$ is Young's modulus. The material behaves
elastically up to the **yield stress** $\sigma_y$; beyond it, deformation is
permanent.

```plot
{"title": "Stress-strain: elastic region then yield", "xLabel": "strain (millistrain)", "yLabel": "stress (MPa)", "xRange": [0, 4], "yRange": [0, 320], "grid": true, "functions": [{"expr": "70*x", "label": "elastic: sigma = E*eps", "color": "#2563eb"}, {"expr": "250", "label": "yield stress sigma_y", "color": "#dc2626"}]}
```

The **factor of safety** (FoS) is the margin between what the material can take
and what the load demands:

$$\text{FoS} = \frac{\sigma_y}{\sigma_{\max}}$$

A FoS of 2 means the part sees half its yield stress at the worst load case.
Optimizers minimise mass *subject to* a stress (strength) constraint and often a
**compliance** (stiffness) objective — so both ideas appear in one problem.

**Next:** the design space, keep-out zones and boundary conditions.
