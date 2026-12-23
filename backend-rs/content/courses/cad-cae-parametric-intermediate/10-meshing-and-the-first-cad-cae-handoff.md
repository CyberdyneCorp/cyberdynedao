
# Meshing and the first CAD-CAE handoff

To simulate, the continuous CAD geometry is discretized into a **mesh** of finite
elements. The solver computes approximate fields (stress, temperature, flow) at
nodes and interpolates between them. **Mesh quality** and **density** control
accuracy: too coarse and the answer is wrong; too fine and the solve is slow.

The hallmark of a trustworthy simulation is a **mesh-convergence study**: refine
the mesh and watch the result approach a limit. Finer meshes reduce
discretization error, typically as a power of element size $h$, so the computed
peak stress converges toward the true value:

$$\text{error} \approx C\,h^{p}, \quad p \ge 1 \;\;\text{for well-formed elements.}$$

```plot
{"title": "Mesh convergence: computed peak stress vs element count", "xLabel": "elements (thousands)", "yLabel": "peak stress (MPa)", "xRange": [1, 40], "yRange": [80, 130], "grid": true, "functions": [{"expr": "120 - 40/sqrt(x)", "label": "converges to ~120 MPa", "color": "#16a34a"}]}
```

```python
import numpy as np

# Richardson-style convergence check on three mesh refinements
h     = np.array([4.0, 2.0, 1.0])         # element size (mm)
sigma = np.array([101.0, 114.0, 119.0])   # peak stress (MPa)

# observed order p from successive halvings
p = np.log((sigma[1]-sigma[0])/(sigma[2]-sigma[1])) / np.log(2)
extrap = sigma[2] + (sigma[2]-sigma[1])/(2**p - 1)   # Richardson extrapolation
print(round(p, 2), round(extrap, 1))      # ~1.38 ~120.6 MPa (mesh-independent)
```

```mermaid
flowchart LR
  CAD["CAD geometry"] --> CLEAN["Defeature - remove tiny fillets/holes"]
  CLEAN --> MESH["Mesh - element type + size"]
  MESH --> BC["Loads + boundary conditions"]
  BC --> SOLVE["Solve"]
  SOLVE --> CONV{"Converged?"}
  CONV -->|"no"| MESH
  CONV -->|"yes"| POST["Post-process results"]
```

**Defeaturing** (removing tiny fillets, logos, fasteners) before meshing avoids
sliver elements and slashes element count without changing the physics that
matters.

**Next:** check your understanding of tables, assemblies and meshing.
