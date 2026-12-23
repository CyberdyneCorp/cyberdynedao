
# How computers represent organic shape

To generate organic form a computer needs a representation. The main families:

```mermaid
flowchart TB
  REP["Shape representation"] --> MESH["Boundary mesh (triangles, STL)"]
  REP --> BREP["Parametric B-rep / NURBS (CAD)"]
  REP --> VOX["Voxels (3D grid of cells)"]
  REP --> SDF["Implicit field / signed distance (SDF)"]
  SDF --> ISO["Marching cubes -> mesh"]
  VOX --> ISO
```

- **Meshes** store the surface as triangles — universal for printing (STL) but
  awkward to edit organically.
- **NURBS/B-rep** are smooth and exact but struggle with very complex topology
  (thousands of holes).
- **Voxels** fill space with a grid — natural for lattices and field data, but
  memory grows as $n^3$.
- **Implicit / signed distance fields (SDF)** store, at each point, the signed
  distance to the surface ($f<0$ inside, $f=0$ on it). They make blending,
  offsetting and booleans trivial — ideal for organic, branching geometry.

A sphere SDF is just $f(\mathbf{p}) = \lVert\mathbf{p}\rVert - r$. Smoothly
**blending** two SDFs gives the rounded, fused junctions that look biological:

```python
import numpy as np

def sphere_sdf(p, center, r):
    return np.linalg.norm(p - center, axis=-1) - r

def smooth_union(d1, d2, k=0.5):
    # Polynomial smooth-min: blends two fields into one organic surface.
    h = np.clip(0.5 + 0.5 * (d2 - d1) / k, 0.0, 1.0)
    return d2 * (1 - h) + d1 * h - k * h * (1 - h)

# Two overlapping blobs fuse with a smooth, fillet-like neck:
grid = np.stack(np.meshgrid(*[np.linspace(-2, 2, 64)] * 3, indexing="ij"), -1)
a = sphere_sdf(grid, np.array([-0.6, 0, 0]), 1.0)
b = sphere_sdf(grid, np.array([0.6, 0, 0]), 1.0)
field = smooth_union(a, b, k=0.4)      # field <= 0 marks the solid
```

Memory cost is why naive voxel grids do not scale — doubling resolution multiplies
storage eightfold:

```plot
{"title": "Voxel-grid memory vs resolution", "xLabel": "grid resolution n (per axis, x10)", "yLabel": "relative memory", "xRange": [1, 10], "yRange": [0, 1100], "grid": true, "functions": [{"expr": "x^3", "label": "memory ~ n^3", "color": "#dc2626"}]}
```

**Next:** quick knowledge check on organic-shape fundamentals.
