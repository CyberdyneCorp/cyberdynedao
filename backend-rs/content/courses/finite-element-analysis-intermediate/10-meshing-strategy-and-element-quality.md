
# Meshing strategy and element quality

The mesh is the single biggest lever on accuracy and cost. **Structured** meshes
(regular quads/hexes) are efficient and accurate; **unstructured** meshes (tris/tets)
fill arbitrary geometry automatically. The art is putting elements where the field
changes fast — at fillets, holes and load points — and coarsening elsewhere.

Element **quality** metrics flag elements that degrade the solve:

- **Aspect ratio** — long thin elements lose accuracy; keep it low.
- **Skewness** — deviation from the ideal shape; high skew distorts the Jacobian.
- **Jacobian ratio** — must stay positive; near-zero signals near-inverted elements.

```python
import numpy as np

# Aspect ratio of a quad element from its node coordinates
quad = np.array([[0, 0], [4.0, 0], [4.0, 0.5], [0, 0.5]])
edges = np.linalg.norm(np.diff(np.vstack([quad, quad[0]]), axis=0), axis=1)
aspect = edges.max() / edges.min()
print(f"edge lengths = {np.round(edges, 2)}, aspect ratio = {aspect:.1f}")
print("warn: aspect ratio > 5" if aspect > 5 else "ok")
```

Always perform **mesh refinement (convergence) studies**: solve on progressively
finer meshes and watch a key result (peak stress) stabilise. Use **mesh grading /
local refinement** near stress concentrations rather than refining everywhere.

```mermaid
flowchart LR
  G["Geometry"] --> SEED["Seed sizes (fine at features)"]
  SEED --> MESH["Generate mesh"]
  MESH --> Q["Check quality: aspect, skew, Jacobian"]
  Q -->|"bad"| SEED
  Q -->|"good"| SOLVE["Solve and converge"]
```

```plot
{"title": "Peak stress vs element size (mesh convergence)", "xLabel": "element size (mm)", "yLabel": "peak stress (MPa)", "xRange": [1, 10], "yRange": [100, 200], "grid": true, "functions": [{"expr": "180 - 60*exp(-0.6*x)", "label": "converged value as size -> 0", "color": "#2563eb"}]}
```

**Next:** the Advanced course — convergence theory, dynamics, nonlinearity and modern methods.
