
# Manufacturability and print-readiness

A beautiful generated shape is worthless if it cannot be built. Turning organic
geometry **print-ready** means enforcing process constraints and repairing the
mesh:

```mermaid
flowchart TB
  GEN["Generated / optimised shape"] --> REPAIR["Repair: watertight, fix normals, remove non-manifold"]
  REPAIR --> CONSTR["Apply DfAM constraints"]
  CONSTR --> OVER["Overhang < critical angle?"]
  CONSTR --> WALL["Min wall / member size?"]
  CONSTR --> TRAP["Trapped powder / escape holes?"]
  OVER --> ORIENT["Optimise build orientation"]
  WALL --> ORIENT
  TRAP --> ORIENT
  ORIENT --> READY["Print-ready build"]
```

Key checks: **minimum wall** (~0.4-1.0 mm), the **overhang rule** (surfaces
steeper than the critical angle, often ~45 deg from horizontal, are
self-supporting), **escape holes** for trapped powder/resin in internal lattices,
and **build-orientation** choice, which trades support volume against strength
anisotropy and surface finish. A per-facet overhang test:

```python
import numpy as np

def needs_support(normals, build_dir=(0, 0, 1), crit_deg=45.0):
    # Flag down-facing facets steeper than the critical overhang angle.
    b = np.asarray(build_dir, float)
    n = normals / np.linalg.norm(normals, axis=1, keepdims=True)
    down = n @ (-b)
    angle_from_horiz = np.degrees(np.arcsin(np.clip(down, -1, 1)))
    return angle_from_horiz > (90.0 - crit_deg)

def support_fraction(normals, **kw):
    return float(needs_support(normals, **kw).mean())
```

The orientation choice is a real optimisation: supported area (hence post-processing
cost) varies strongly with tilt, with a clear minimum away from the worst angle:

```plot
{"title": "Support volume vs build-orientation tilt", "xLabel": "tilt angle (rad)", "yLabel": "relative support volume", "xRange": [0.05, 1.5], "yRange": [0, 8], "grid": true, "functions": [{"expr": "1/sin(x)", "label": "flat overhangs need the most support", "color": "#dc2626"}]}
```

TPMS infill helps here: it is **self-supporting** and self-draining, so organic
lattices often need no internal supports at all.

**Next:** an end-to-end prompt-to-part pipeline.
