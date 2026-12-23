
# Normal and shear stress

**Stress** measures how hard the internal material is pushed at a point: force
per unit area, in pascals ($1\,\text{Pa}=1\,\text{N/m}^2$; engineering usually
works in MPa). Cut a loaded member and look at the internal force on the exposed
face. The component **perpendicular** to the face is **normal stress**:

$$\sigma = \frac{N}{A},$$

tensile when it pulls the face outward, compressive when it pushes in. The
component **tangent** to the face is **shear stress**:

$$\tau = \frac{V}{A}.$$

For a bar of cross-section $A$ pulled by an axial force $N$, the average normal
stress is uniform across the section. Larger force or smaller area means more
stress — and stress, not force, is what the material actually "feels":

```plot
{"title": "Axial stress vs applied force (A = 100 mm^2)", "xLabel": "axial force N (kN)", "yLabel": "stress sigma (MPa)", "xRange": [0, 50], "yRange": [0, 500], "grid": true, "functions": [{"expr": "10*x", "label": "sigma = N/A", "color": "#2563eb"}]}
```

Stress is a *property of a point and a plane*: rotate the cut and the split
between normal and shear changes, even though the load is unchanged. That idea
matures later into the stress tensor and Mohr's circle.

```mermaid
flowchart LR
  L["External load"] --> C["Imaginary cut"]
  C --> N["Normal component -> sigma = N/A"]
  C --> S["Tangential component -> tau = V/A"]
```

**Next:** how the material deforms — normal and shear strain.
