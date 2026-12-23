
# Signed distance fields and implicit modelling

A **signed distance field (SDF)** assigns every point in space the signed distance
to a surface: $f(\mathbf{p}) < 0$ inside, $>0$ outside, $=0$ on the surface. This
implicit representation makes organic operations algebraic. **Booleans** are
min/max:

$$f_{\cup} = \min(f_1,f_2),\quad f_{\cap}=\max(f_1,f_2),\quad f_{-}=\max(f_1,-f_2),$$

and an **offset** (thickening a shell) is just $f \mapsto f - t$. The magic for
organic form is the **smooth minimum**, which replaces sharp boolean seams with
fillets.

```mermaid
flowchart LR
  PRIM["Primitive SDFs (sphere, box, torus)"] --> OPS["Ops: smooth union / subtract / offset"]
  OPS --> FIELD["Combined scalar field f(p)"]
  FIELD --> ISO["Isosurface f = 0"]
  ISO --> MESH["Marching cubes -> printable mesh"]
```

A property worth knowing: a **true** SDF satisfies the **eikonal equation**
$\lVert\nabla f\rVert = 1$, so the gradient gives the exact surface normal — handy
for shading, offsetting and ray-marching. Booleans via min/max can break this, so
fields are sometimes re-distanced.

```python
import numpy as np

def box_sdf(p, half):
    q = np.abs(p) - half
    return (np.linalg.norm(np.maximum(q, 0.0), axis=-1)
            + np.minimum(np.max(q, axis=-1), 0.0))

def smin(a, b, k=0.3):                 # smooth minimum (exponential form)
    return -np.log(np.exp(-k * a) + np.exp(-k * b)) / k

def normal(field_fn, p, eps=1e-3):     # gradient ~ surface normal
    g = np.array([
        field_fn(p + d) - field_fn(p - d)
        for d in (np.array([eps,0,0]), np.array([0,eps,0]), np.array([0,0,eps]))
    ])
    return g / (np.linalg.norm(g) + 1e-9)
```

The smooth-union **blend radius** $k$ controls how organic the junction looks:
small $k$ keeps a sharp seam, large $k$ swells a generous fillet (and adds
material), so it trades aesthetics against mass:

```plot
{"title": "Blend fillet radius vs smoothing parameter k", "xLabel": "smoothing k", "yLabel": "effective fillet radius (mm)", "xRange": [0.1, 4], "yRange": [0, 5], "grid": true, "functions": [{"expr": "1.2*sqrt(x)", "label": "larger k -> rounder, heavier junction", "color": "#2563eb"}]}
```

**Next:** the mathematics of TPMS and lattices.
