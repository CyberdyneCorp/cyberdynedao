
# TPMS and lattice mathematics

**Triply periodic minimal surfaces (TPMS)** are defined by a single implicit
equation, making them ideal for parametric organic infill. The **gyroid**,
**Schwarz-P** and **diamond** approximations are:

$$\text{gyroid: } \sin x\cos y+\sin y\cos z+\sin z\cos x = c,$$
$$\text{Schwarz-P: } \cos x+\cos y+\cos z = c,$$

where the arguments are scaled by $2\pi/a$ for cell size $a$, and the level $c$
(or a thickness offset) sets the **relative density**. Thresholding the field at
$|f|<t$ produces a **sheet** TPMS (a double-walled shell); thresholding $f<c$
gives a **solid-network** TPMS.

```mermaid
flowchart TB
  EQ["Implicit TPMS equation f(x,y,z)"] --> SCALE["Scale by 2*pi/a (cell size)"]
  SCALE --> LVL["Choose level c / thickness t"]
  LVL --> DENS["Sets relative density"]
  DENS --> SAMPLE["Sample on voxel grid"]
  SAMPLE --> MC["Marching cubes -> mesh"]
```

TPMS are attractive because they are **smooth, self-supporting** (good for
printing) and have **near-zero mean curvature**, so no stress raisers. Their
stiffness follows Gibson-Ashby scaling; gyroids behave close to
bending-dominated, $E^*/E_s \propto \bar{\rho}^{\,2}$.

```python
import numpy as np

def gyroid_field(x, y, z, a=10.0):
    k = 2 * np.pi / a
    return (np.sin(k*x)*np.cos(k*y)
            + np.sin(k*y)*np.cos(k*z)
            + np.sin(k*z)*np.cos(k*x))

n = 80
g = np.linspace(0, 30, n)
X, Y, Z = np.meshgrid(g, g, g, indexing="ij")
f = gyroid_field(X, Y, Z, a=10.0)
t = 0.6                                 # sheet thickness offset
sheet = np.abs(f) < t                   # double-walled gyroid sheet
print("relative density:", round(sheet.mean(), 3))
```

You can **grade** a lattice by making the cell size $a$ or thickness $t$ vary with
position — denser where stress is high — mimicking bone. Density scales roughly
linearly with the thickness offset over the useful range:

```plot
{"title": "Gyroid relative density vs thickness offset", "xLabel": "thickness offset t", "yLabel": "relative density", "xRange": [0.1, 1.6], "yRange": [0, 0.6], "grid": true, "functions": [{"expr": "0.33*x", "label": "thicker walls -> denser, stiffer", "color": "#16a34a"}]}
```

**Next:** procedural growth models for branching, natural form.
