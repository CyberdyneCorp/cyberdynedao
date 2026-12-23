
# Factor of safety and allowable stress

A real design never runs at the failure stress. The **factor of safety** (FoS)
is the ratio of a failure measure to the actual working value:

$$n = \frac{\sigma_{\text{fail}}}{\sigma_{\text{allow}}},$$

where $\sigma_{\text{fail}}$ is usually the yield strength $\sigma_y$ (or
ultimate $\sigma_u$ for brittle materials). Designers size members so the
**allowable (working) stress** stays below the limit:

$$\sigma_{\text{allow}} = \frac{\sigma_y}{n}.$$

Typical $n$ runs from ~1.5 for well-characterised aerospace structures to 3-5
for civil structures with uncertain loads. As $n$ rises, allowable stress falls,
so the part gets larger and heavier — safety trades against weight and cost:

```plot
{"title": "Allowable stress vs factor of safety (sigma_y = 250 MPa)", "xLabel": "factor of safety n", "yLabel": "allowable stress (MPa)", "xRange": [1, 6], "yRange": [0, 260], "grid": true, "functions": [{"expr": "250/x", "label": "sigma_allow = sigma_y / n", "color": "#2563eb"}]}
```

Modern codes (e.g. AISC LRFD, Eurocode) refine this into **load and resistance
factor design (LRFD)**, applying separate partial factors to loads and to
material resistance rather than a single lumped FoS.

```mermaid
flowchart LR
  M["Material strength sigma_y"] --> A["Divide by FoS n"]
  A --> W["Allowable stress"]
  W --> D["Size member: sigma_actual <= sigma_allow"]
```

**Next:** the Intermediate course — axial, torsion and bending, quantitatively.
