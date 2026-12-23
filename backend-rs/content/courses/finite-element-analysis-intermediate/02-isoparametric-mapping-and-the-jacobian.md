
# Isoparametric mapping and the Jacobian

Real meshes have distorted, curved-sided elements. Rather than integrate over each
oddly shaped element, we map every element to a single **reference (parent)
element** in natural coordinates $\xi$ and integrate there. In an **isoparametric**
element the *same* shape functions interpolate both the field and the geometry:

$$x(\xi) = \sum_i N_i(\xi)\,x_i, \qquad u(\xi) = \sum_i N_i(\xi)\,u_i.$$

Derivatives in physical space need the **Jacobian** $J = dx/d\xi = \sum_i
(dN_i/d\xi)\,x_i$, which relates the two coordinate systems:

$$\frac{dN_i}{dx} = \frac{1}{J}\frac{dN_i}{d\xi}, \qquad dx = J\,d\xi.$$

The determinant $\det J$ is the local stretch/area scale; it **must be positive
everywhere** — a zero or negative Jacobian means a folded or inverted element,
which corrupts the solve.

```python
import numpy as np

# 4-node quad, slightly distorted; evaluate Jacobian at the centre (xi=eta=0)
nodes = np.array([[0.0, 0.0], [2.2, 0.1], [2.0, 1.0], [0.1, 1.1]])
# dN/dxi, dN/deta for bilinear quad at (0,0):
dN_dxi = 0.25 * np.array([-1, 1, 1, -1])
dN_deta = 0.25 * np.array([-1, -1, 1, 1])
J = np.array([dN_dxi @ nodes, dN_deta @ nodes])
print("Jacobian:\n", J)
print(f"det(J) = {np.linalg.det(J):.4f}  (must be > 0)")
```

```mermaid
flowchart LR
  R["Reference element (xi, eta)"] --> MAP["x = sum N_i x_i"]
  MAP --> P["Physical distorted element"]
  P --> J["Jacobian J = dx/d xi"]
  J --> INT["Integrate in reference space"]
```

**Next:** evaluating those integrals numerically — Gauss quadrature.
