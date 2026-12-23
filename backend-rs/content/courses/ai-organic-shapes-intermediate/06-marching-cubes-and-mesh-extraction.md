
# Marching cubes and mesh extraction

Implicit fields and voxel data must become a **boundary mesh** to be printed. The
standard algorithm is **marching cubes**: march a cube through the voxel grid,
classify its 8 corners as inside/outside the isolevel, look up the resulting
triangle pattern (256 cases reduced to 15 by symmetry), and place vertices on
edges by **linear interpolation** of the field.

```mermaid
flowchart LR
  FIELD["Scalar field on voxel grid"] --> CELL["For each cube of 8 corners"]
  CELL --> CLASS["Classify corners vs isolevel -> 8-bit index"]
  CLASS --> LUT["Edge table + triangle table lookup"]
  LUT --> INTERP["Interpolate vertex on each crossed edge"]
  INTERP --> TRI["Emit triangles -> watertight mesh"]
```

Edge interpolation places the vertex where the field equals the isolevel $c$
between corner values $f_a,f_b$:

$$t = \frac{c - f_a}{f_b - f_a},\qquad \mathbf{v} = \mathbf{p}_a + t(\mathbf{p}_b-\mathbf{p}_a).$$

```python
import numpy as np
from skimage.measure import marching_cubes

def field_to_mesh(field, isolevel=0.0, spacing=(0.5, 0.5, 0.5)):
    # Extract a watertight triangle mesh from a 3D scalar field.
    verts, faces, normals, _ = marching_cubes(field, level=isolevel, spacing=spacing)
    return verts, faces, normals

# Mesh complexity grows with resolution; triangle count tracks surface area / h^2
```

Mesh **resolution** trades fidelity for size: the triangle count scales with
surface area divided by the squared voxel spacing $h$, so halving $h$ roughly
quadruples triangles. **Dual contouring** is an alternative that preserves sharp
edges using the field gradient (Hermite data), useful when organic forms meet flat
machined faces.

```plot
{"title": "Marching-cubes triangle count vs voxel spacing", "xLabel": "voxel spacing h (mm)", "yLabel": "relative triangle count", "xRange": [0.2, 2], "yRange": [0, 30], "grid": true, "functions": [{"expr": "1/x^2", "label": "triangles ~ area / h^2", "color": "#dc2626"}]}
```

**Next:** learned shape representations — neural fields and latent spaces.
