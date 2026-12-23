
# Numerical conduction and CFD

Real geometries lack closed-form solutions. The **heat equation**

$$\frac{\partial T}{\partial t} = \alpha\nabla^2 T + \frac{\dot q}{\rho c_p}$$

is discretized on a grid. For 2-D steady conduction, a central finite-difference
on a uniform mesh gives the classic five-point stencil: each interior node is the
average of its four neighbours,

$$T_{i,j} = \tfrac{1}{4}\,(T_{i+1,j}+T_{i-1,j}+T_{i,j+1}+T_{i,j-1}),$$

solved by Gauss-Seidel/SOR iteration or a sparse direct solver. Transient
problems add stability limits — explicit schemes require $Fo \le 1/2$ (1-D) for
stability; implicit (Crank-Nicolson) schemes are unconditionally stable. Full
**CFD** (finite volume, e.g. OpenFOAM/ANSYS Fluent) couples this with the
Navier-Stokes equations to resolve convection too.

```plot
{"title": "Explicit scheme: error decay vs iterations (convergence)", "xLabel": "iteration (10s)", "yLabel": "residual (relative)", "xRange": [0, 10], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "iterative convergence", "color": "#16a34a"}]}
```

```python
import numpy as np

def laplace_2d(n=41, tol=1e-5):
    T = np.zeros((n, n))
    T[0, :] = 100.0              # top edge hot, others 0 (Dirichlet BCs)
    for _ in range(20000):
        Tn = T.copy()
        T[1:-1, 1:-1] = 0.25 * (
            Tn[2:, 1:-1] + Tn[:-2, 1:-1] + Tn[1:-1, 2:] + Tn[1:-1, :-2]
        )
        if np.max(np.abs(T - Tn)) < tol:
            break
    return T

T = laplace_2d()
print(f"centre temperature = {T[20, 20]:.2f} degC")
```

**Next:** radiation exchange between surfaces with view factors.
