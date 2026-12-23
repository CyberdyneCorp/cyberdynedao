
# The 2D structural element and the B-matrix

For 2D solids each node has two displacement DOFs $(u, v)$. The **strain-
displacement matrix** $\mathbf{B}$ holds the shape-function derivatives and maps
nodal displacements to the strain vector $\{\varepsilon_x, \varepsilon_y,
\gamma_{xy}\}$:

$$\boldsymbol{\varepsilon} = \mathbf{B}\,\mathbf{u}^e.$$

With the elastic **constitutive matrix** $\mathbf{D}$ (plane stress or plane
strain), the element stiffness is the integral

$$\mathbf{k}^e = \int_{\Omega^e} \mathbf{B}^{\mathsf T}\,\mathbf{D}\,\mathbf{B}\;t\,d\Omega
= \sum_p w_p\,(\det J)_p\,\mathbf{B}_p^{\mathsf T}\mathbf{D}\,\mathbf{B}_p\,t.$$

The **constant-strain triangle (CST)** has constant $\mathbf{B}$, so its stiffness
needs no quadrature:

```python
import numpy as np

# CST element; plane stress
xy = np.array([[0.0, 0.0], [2.0, 0.0], [0.0, 1.0]])  # node coords (m)
E, nu, t = 200e9, 0.3, 0.01
x, y = xy[:, 0], xy[:, 1]
b = np.array([y[1] - y[2], y[2] - y[0], y[0] - y[1]])
c = np.array([x[2] - x[1], x[0] - x[2], x[1] - x[0]])
Area = 0.5 * abs((x[1] - x[0]) * (y[2] - y[0]) - (x[2] - x[0]) * (y[1] - y[0]))
B = np.zeros((3, 6))
B[0, 0::2] = b; B[1, 1::2] = c
B[2, 0::2] = c; B[2, 1::2] = b
B /= (2 * Area)
D = E / (1 - nu ** 2) * np.array([[1, nu, 0], [nu, 1, 0], [0, 0, (1 - nu) / 2]])
ke = t * Area * B.T @ D @ B
print(f"ke shape {ke.shape}, symmetric: {np.allclose(ke, ke.T)}")
```

Quads use Gauss integration of the same $\mathbf{B}^{\mathsf T}\mathbf{D}\mathbf{B}$
form. This single expression underlies all 2D/3D stress analysis.

**Next:** the same machinery applied to heat conduction.
