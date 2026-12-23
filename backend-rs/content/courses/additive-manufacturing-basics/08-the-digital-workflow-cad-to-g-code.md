
# The digital workflow: CAD to G-code

Every print travels a **digital thread**. The CAD solid is tessellated into an
**STL** (a triangle mesh of the surface) or the richer **3MF** (units, color,
materials). A **slicer** (Cura, PrusaSlicer, Bambu Studio) intersects the mesh
with horizontal planes, generates **perimeters, infill and supports**, and emits
**G-code** — line-by-line motion and extrusion commands.

```mermaid
flowchart LR
  SOLID["CAD solid (B-rep)"] --> STL["STL mesh (triangles)"]
  STL --> REPAIR["Repair: watertight, normals"]
  REPAIR --> SLICE["Slice + toolpath planning"]
  SLICE --> PREVIEW["Preview / collision check"]
  PREVIEW --> GCODE["G-code"]
```

STL **resolution** is a faceting trade-off: the **chord error** $\delta$ between
a circle of radius $R$ and its flat facet relates to the facet half-angle. For a
segment spanning angle $\theta$:

$$\delta = R\left(1 - \cos\tfrac{\theta}{2}\right).$$

A coarse export shows visible facets; too fine an export bloats the file. A tiny
slicer in Python shows the core idea — intersect each triangle with a Z-plane:

```python
import numpy as np

def slice_layer(triangles, z):
    # Return line segments where mesh triangles cross plane Z = z.
    segments = []
    for tri in triangles:                  # tri: 3x3 array of vertices
        below = tri[:, 2] < z
        if below.all() or (~below).all():
            continue                       # triangle doesn't cross the plane
        pts = []
        for i in range(3):
            a, b = tri[i], tri[(i + 1) % 3]
            if (a[2] < z) != (b[2] < z):   # edge crosses z
                f = (z - a[2]) / (b[2] - a[2])
                pts.append(a + f * (b - a))
        if len(pts) == 2:
            segments.append((pts[0][:2], pts[1][:2]))
    return segments
```

```plot
{"title": "STL chord (faceting) error vs facet angle, R = 10 mm", "xLabel": "facet angle theta (rad)", "yLabel": "chord error delta (mm)", "xRange": [0.05, 0.8], "yRange": [0, 0.8], "grid": true, "functions": [{"expr": "10*(1-cos(x/2))", "label": "delta = R(1 - cos(theta/2))", "color": "#dc2626"}]}
```

**Next:** quick knowledge check on AM fundamentals.
