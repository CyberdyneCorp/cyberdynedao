
# Meshes: structured, unstructured and quality

The **mesh** (grid) is the set of cells that tile the domain. Its type and
quality strongly affect accuracy, convergence and cost.

- **Structured** — ordered (i, j, k) hexahedra; efficient and accurate but hard
  on complex shapes.
- **Unstructured** — arbitrary connectivity of tetrahedra/polyhedra; flexible for
  industrial geometry, the workhorse of modern solvers.
- **Hybrid** — structured prism layers near walls (to resolve boundary layers)
  plus unstructured cells in the bulk.

Quality metrics gate a usable mesh: **skewness** (cell distortion, keep low),
**aspect ratio**, **orthogonality** (face-normal alignment) and **smooth growth
ratio** ($<1.2$ typical). Poor cells cause numerical diffusion, slow convergence
or divergence.

```mermaid
flowchart TB
  M["Mesh"] --> S["Structured (hex)"]
  M --> U["Unstructured (tet/poly)"]
  M --> H["Hybrid (prism BL + bulk)"]
  M --> Q["Quality: skewness, aspect ratio, orthogonality"]
```

```plot
{"title": "Solution error vs cell count (more cells, less error)", "xLabel": "log10(cell count)", "yLabel": "discretisation error (normalised)", "xRange": [3, 7], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-(x-3))", "label": "error falls with refinement", "color": "#2563eb"}]}
```

```python
import numpy as np

# Estimate cells in a structured box mesh from target spacing
Lx, Ly, Lz = 2.0, 1.0, 0.5         # domain, m
dx = 0.01                          # target cell size, m
cells = (Lx/dx)*(Ly/dx)*(Lz/dx)
print(f"~{cells:.2e} cells for dx={dx*1000:.0f} mm")
```

**Next:** how we tell the solver about the physical edges — boundary conditions.
