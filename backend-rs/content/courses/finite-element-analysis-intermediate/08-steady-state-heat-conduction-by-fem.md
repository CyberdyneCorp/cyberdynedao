
# Steady-state heat conduction by FEM

FEM is not limited to structures. Steady **heat conduction** obeys the Poisson
equation $\nabla\!\cdot(k\nabla T) + Q = 0$, whose weak form yields a **conductivity
matrix** that is the thermal analogue of stiffness:

$$\mathbf{K}_T\,\mathbf{T} = \mathbf{Q}, \qquad
\mathbf{K}_T^e = \int_{\Omega^e} k\,\mathbf{B}_T^{\mathsf T}\mathbf{B}_T\,d\Omega.$$

Here $\mathbf{T}$ holds nodal temperatures and $\mathbf{B}_T$ contains the
shape-function gradients. **Dirichlet** BCs fix temperatures; **Neumann** BCs apply
heat flux; **convection** (Robin) BCs add a boundary term $hA$ to $\mathbf{K}_T$
and $h A T_\infty$ to the load. The structure of the solve is identical to the
structural case — only the physics in the element integral changes.

```python
import numpy as np

# 1D wall, 4 linear elements; left face fixed at 100 C, right convects to 20 C
n_el = 4
k, A, L = 30.0, 1.0, 0.2       # W/mK, m^2, m
h, Tinf = 25.0, 20.0           # convection coefficient, ambient
le = L / n_el
ke = k * A / le * np.array([[1.0, -1.0], [-1.0, 1.0]])
K = np.zeros((n_el + 1, n_el + 1))
F = np.zeros(n_el + 1)
for e in range(n_el):
    K[e:e + 2, e:e + 2] += ke
K[-1, -1] += h * A             # convection at right node
F[-1] += h * A * Tinf
# Dirichlet at node 0: T0 = 100
T0 = 100.0
F -= K[:, 0] * T0
T = np.zeros(n_el + 1); T[0] = T0
T[1:] = np.linalg.solve(K[1:, 1:], F[1:])
print("nodal temperatures (C):", np.round(T, 2))
```

```plot
{"title": "Temperature profile across a conducting wall", "xLabel": "position through wall (mm)", "yLabel": "temperature (C)", "xRange": [0, 200], "yRange": [20, 100], "grid": true, "functions": [{"expr": "100 - 0.35*x", "label": "near-linear conduction profile", "color": "#dc2626"}]}
```

**Next:** building a good mesh and judging element quality.
