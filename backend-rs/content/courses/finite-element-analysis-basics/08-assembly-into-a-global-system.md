
# Assembly into a global system

A structure is a collection of elements that share nodes. **Assembly** adds each
element's stiffness contribution into the right slots of a large **global
stiffness matrix** $\mathbf{K}$, indexed by the global node (and DOF) numbers.
Where two elements meet at a node, their entries **superpose**:

$$\mathbf{K}\,\mathbf{u} = \mathbf{F}.$$

For two bars in series (nodes 0-1-2) the assembled $3\times3$ matrix adds the
$1$-$1$ corner of element A to the $1$-$1$ corner of element B at the shared node.
Raw $\mathbf{K}$ is singular until **boundary conditions** remove rigid-body
motion; we then solve the reduced system.

```python
import numpy as np

E, A, L = 200e9, 1e-4, 0.5
k = E * A / L
ke = k * np.array([[1.0, -1.0], [-1.0, 1.0]])

K = np.zeros((3, 3))
for n in (0, 1):                 # elements 0-1 and 1-2
    K[n:n + 2, n:n + 2] += ke    # scatter-add (assembly)

# Node 0 fixed; force P at the free end (node 2)
P = 30e3
Kr = K[1:, 1:]                   # apply Dirichlet BC by deleting row/col 0
u = np.linalg.solve(Kr, np.array([0.0, P]))
print(f"u1 = {u[0] * 1e3:.4f} mm, u2 (tip) = {u[1] * 1e3:.4f} mm")
```

The pattern — *form element matrix -> scatter into global -> apply BCs -> solve*
— is identical for thousands of elements; only the bookkeeping grows.

```mermaid
flowchart LR
  E1["Element A matrix"] --> G["Global K (scatter-add)"]
  E2["Element B matrix"] --> G
  G --> BC["Apply boundary conditions"]
  BC --> SOL["Solve K u = F"]
```

**Next:** what FEM is used for in practice.
