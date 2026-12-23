
# What is a fluid? The continuum hypothesis

A **fluid** is a substance that cannot resist a shear stress at rest — it keeps
deforming for as long as the stress is applied. That is the defining contrast
with a solid, which reaches a static strain. Both liquids and gases are fluids;
they differ mainly in compressibility.

We almost never track individual molecules. Instead we use the **continuum
hypothesis**: properties such as density and velocity are smooth fields defined
at every point. This is valid when the **Knudsen number** is small,

$$\mathrm{Kn} = \frac{\lambda}{L} \ll 1,$$

where $\lambda$ is the molecular mean free path and $L$ the smallest length scale
of interest. For air at sea level $\lambda \approx 68\,\text{nm}$, so the
continuum picture holds for almost all engineering devices but breaks down in
micro/nano flows and rarefied gases.

A fluid responds to shear with a **strain rate**, not a strain. For most common
fluids the shear stress grows linearly with the velocity gradient (Newtonian
behaviour):

```plot
{"title": "Shear stress vs strain rate", "xLabel": "strain rate du/dy (1/s)", "yLabel": "shear stress tau (Pa)", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "0.9*x", "label": "Newtonian (constant mu)", "color": "#2563eb"}, {"expr": "0.4*x^1.4", "label": "shear-thickening", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  M["Matter"] --> S["Solid: resists shear, finite strain"]
  M --> F["Fluid: deforms continuously under shear"]
  F --> L["Liquid: nearly incompressible"]
  F --> G["Gas: compressible"]
```

**Next:** the properties that quantify how a fluid behaves — density and viscosity.
