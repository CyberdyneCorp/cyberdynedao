
# Newton-Euler equations of motion

The **Newton-Euler** approach writes the unconstrained dynamics body-by-body and appends the joint reactions as forces $\boldsymbol\Phi_{\mathbf q}^{\mathsf T}\boldsymbol\lambda$, where $\boldsymbol\lambda$ are **Lagrange multipliers** (the constraint forces). For the full system,
$$\mathbf M\,\ddot{\mathbf q} + \boldsymbol\Phi_{\mathbf q}^{\mathsf T}\boldsymbol\lambda = \mathbf Q,$$
where $\mathbf M$ is the (often block-diagonal) **mass matrix**, $\mathbf Q$ the applied/generalized forces, and $\boldsymbol\Phi_{\mathbf q}^{\mathsf T}\boldsymbol\lambda$ the reaction. For a planar body the mass block is $\mathrm{diag}(m,m,I_G)$.

Pairing this with the acceleration-level constraint $\boldsymbol\Phi_{\mathbf q}\ddot{\mathbf q}=\boldsymbol\gamma$ gives the **augmented (KKT) system** solved at every instant:
$$\begin{bmatrix}\mathbf M & \boldsymbol\Phi_{\mathbf q}^{\mathsf T}\\ \boldsymbol\Phi_{\mathbf q} & \mathbf 0\end{bmatrix}\begin{bmatrix}\ddot{\mathbf q}\\ \boldsymbol\lambda\end{bmatrix}=\begin{bmatrix}\mathbf Q\\ \boldsymbol\gamma\end{bmatrix}.$$
Solve it for $\ddot{\mathbf q}$ and $\boldsymbol\lambda$, then integrate. The reactions come out *for free*, which is why this form dominates general-purpose codes.

```python
import numpy as np
def accel_and_lambda(M, Phiq, Q, gamma):
    n, m = M.shape[0], Phiq.shape[0]
    K = np.block([[M, Phiq.T], [Phiq, np.zeros((m, m))]])
    rhs = np.concatenate([Q, gamma])
    sol = np.linalg.solve(K, rhs)
    return sol[:n], sol[n:]      # qddot, lambda
M = np.diag([2.0, 2.0, 0.5])
Phiq = np.array([[1.0, 0, 0], [0, 1.0, 0]])   # pin at origin
qdd, lam = accel_and_lambda(M, Phiq, np.array([0, -19.62, 0.0]), np.zeros(2))
print("qddot:", np.round(qdd, 3), " lambda (reaction):", np.round(lam, 2))
```

**Next:** the energy-based alternative — Lagrange's equations.
