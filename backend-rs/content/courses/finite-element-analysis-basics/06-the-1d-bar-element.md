
# The 1D bar element

Apply the weak form to one 2-node bar of length $L$, area $A$, modulus $E$. With
$u(x) = N_1 u_1 + N_2 u_2$, the strain is $\varepsilon = du/dx = (u_2-u_1)/L$, a
constant. Substituting the shape-function derivatives into the weak form gives the
**element stiffness matrix**:

$$\mathbf{k}^e = \frac{EA}{L}\begin{bmatrix} 1 & -1 \\ -1 & 1 \end{bmatrix},
\qquad \mathbf{k}^e \mathbf{u}^e = \mathbf{f}^e.$$

It is symmetric, singular (an unconstrained bar can translate freely), and looks
exactly like a linear spring of stiffness $k = EA/L$ — FEM recovers the physics we
already know.

```plot
{"title": "Bar element acts like a spring: force vs elongation", "xLabel": "elongation (mm)", "yLabel": "axial force (kN)", "xRange": [0, 2], "yRange": [0, 80], "grid": true, "functions": [{"expr": "40*x", "label": "F = (EA/L) * delta", "color": "#2563eb"}]}
```

```python
import numpy as np

E, A, L = 200e9, 1e-4, 0.5     # Pa, m^2, m
k = E * A / L
ke = k * np.array([[1.0, -1.0], [-1.0, 1.0]])
# Fix node 0, pull node 1 with P = 30 kN: solve k * u1 = P
P = 30e3
u1 = P / k
print(f"k = {k:.3e} N/m, tip displacement = {u1 * 1e3:.4f} mm")
print("element stiffness:\n", ke)
```

The same derivation, with more nodes or in 2D/3D, produces every other element —
only the shape functions and the integral change.

**Next:** putting elements together by assembly.
