
# Transverse shear stress in beams

Bending moment produces normal stress; the accompanying **shear force** $V$
produces **transverse shear stress** through the cross-section, given by the
**shear formula**:

$$\tau = \frac{V\,Q}{I\,t},$$

where $Q$ is the **first moment of area** of the part of the section beyond the
point of interest, $I$ the second moment of area and $t$ the width there. Unlike
bending stress, shear stress is **zero at the top and bottom** fibres and
**maximum at the neutral axis**.

For a rectangular section the distribution is parabolic, peaking at
$\tau_{\max}=\tfrac{3}{2}\,V/A$ — 50 % higher than the average $V/A$:

```plot
{"title": "Parabolic shear stress across a rectangular section", "xLabel": "distance from neutral axis y (mm)", "yLabel": "shear stress tau (MPa)", "xRange": [-50, 50], "yRange": [0, 4], "grid": true, "functions": [{"expr": "3 - 0.0012*x^2", "label": "tau ~ (1 - (2y/h)^2)", "color": "#dc2626"}]}
```

```python
import numpy as np

V = 10e3
b, h = 0.05, 0.10
A = b*h
I = b*h**3/12
y = np.linspace(-h/2, h/2, 101)
Q = b*(h**2/8 - y**2/2)        # first moment above y
tau = V*Q/(I*b)
print(f"tau_max = {tau.max()/1e3:.2f} kPa, 1.5*V/A = {1.5*V/A/1e3:.2f} kPa")
```

In thin-walled sections (I-beams, channels) shear flows around the walls — the
**shear flow** $q=\tau t = VQ/I$ — and locating the **shear centre** prevents
unwanted twisting. Short, heavily loaded beams can be shear-critical rather than
bending-critical.

**Next:** the Advanced course — deflection, buckling, combined loading and FEM.
