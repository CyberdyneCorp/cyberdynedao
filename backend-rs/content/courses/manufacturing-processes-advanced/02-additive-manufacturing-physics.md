
# Additive manufacturing physics

Powder-bed fusion (laser/electron beam) and directed energy deposition build
parts by melting metal track by track. The single most useful scalar is the
**volumetric energy density**:

$$E_v = \frac{P}{v\,h\,t}$$

with laser power $P$, scan speed $v$, hatch spacing $h$ and layer thickness $t$.
Too low $E_v$ leaves **lack-of-fusion** voids; too high causes **keyholing** and
gas porosity. A printable **process window** lives between these bounds.

```plot
{"title": "Process window: relative density vs energy density", "xLabel": "volumetric energy density (J/mm^3)", "yLabel": "relative density (%)", "xRange": [20, 120], "yRange": [90, 101], "grid": true, "functions": [{"expr": "100 - 0.01*(x-70)^2", "label": "density(E_v)", "color": "#2563eb"}]}
```

```python
import numpy as np

def energy_density(P, v, h, t):
    return P / (v * h * t)           # W / (mm/s * mm * mm) = J/mm^3

# sweep speed at fixed power and find the in-window band (60-90 J/mm^3)
P, h, t = 200.0, 0.10, 0.03          # W, mm, mm
for v in np.arange(400, 1600, 100):  # mm/s
    Ev = energy_density(P, v, h, t)
    tag = "OK" if 60 <= Ev <= 90 else "out"
    print(f"v={v:4.0f} mm/s  E_v={Ev:5.1f} J/mm^3  [{tag}]")
```

Rapid solidification gives fine microstructures but steep thermal gradients and
**residual stress** that warp parts and demand support structures or stress
relief. Post-processing (HIP to close pores, machining critical surfaces) is
usually part of the AM workflow, not optional.

**Next:** optimising machining parameters and cost.
