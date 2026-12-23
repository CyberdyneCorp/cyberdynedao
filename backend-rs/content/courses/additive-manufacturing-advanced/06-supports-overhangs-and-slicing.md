
# Supports, overhangs and slicing

Overhanging features need **support structures** to anchor them, conduct heat and
resist recoater forces. The **overhang rule of thumb**: surfaces steeper than the
**critical angle** (often ~45° from horizontal) are self-supporting; shallower
ones sag or curl. Support **must be removable**, so designers balance build
success against post-processing labor.

```mermaid
flowchart TB
  GEOM["Sliced geometry"] --> DETECT["Detect overhangs < critical angle"]
  DETECT --> GEN["Generate supports (tree / block / lattice)"]
  GEN --> ANCHOR["Anchor + heat sink + recoater stability"]
  ANCHOR --> PRINT["Print"]
  PRINT --> REMOVE["Remove supports -> finish surface"]
```

Required support **area** grows sharply as features approach horizontal — roughly
inversely with the sine of the inclination above the critical angle. Orienting a
part to minimize supported area is a real optimization:

```plot
{"title": "Relative support area vs overhang angle", "xLabel": "surface angle from horizontal theta (rad)", "yLabel": "relative support area", "xRange": [0.15, 1.55], "yRange": [0, 7], "grid": true, "functions": [{"expr": "1/sin(x)", "label": "more support as surfaces flatten", "color": "#dc2626"}]}
```

A simple per-facet overhang test, given mesh facet normals, in Python:

```python
import numpy as np

def needs_support(normals, build_dir=(0, 0, 1), crit_deg=45.0):
    # Flag downward-facing facets steeper than the critical overhang angle.
    b = np.asarray(build_dir, float)
    n = normals / np.linalg.norm(normals, axis=1, keepdims=True)
    cos_to_down = n @ (-b)                       # how down-facing the facet is
    angle_from_horiz = np.degrees(np.arcsin(np.clip(cos_to_down, -1, 1)))
    return angle_from_horiz > (90.0 - crit_deg)  # too overhung -> support
```

Slicing then sets layer height (adaptive layers thin only where curvature is
high), perimeters, and the support interface gap for clean removal.

**Next:** simulation, machine learning and in-situ monitoring.
