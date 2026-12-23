
# The descriptor form: differential-algebraic equations

Stack the equations of motion with the position-level constraints and you get a **differential-algebraic equation (DAE)** system, not an ODE:
$$\mathbf M\ddot{\mathbf q}+\boldsymbol\Phi_{\mathbf q}^{\mathsf T}\boldsymbol\lambda=\mathbf Q,\qquad \boldsymbol\Phi(\mathbf q,t)=\mathbf 0.$$
The algebraic constraint $\boldsymbol\Phi=\mathbf 0$ has no derivative of $\boldsymbol\lambda$ in it — that is what makes it a DAE. Its **differentiation index** is 3 (you must differentiate $\boldsymbol\Phi$ three times to recover an ODE for $\boldsymbol\lambda$), and high index makes naive integration unstable.

Two coping strategies: solve at the **acceleration level** (index reduced to 1) using the KKT system from the Newton-Euler lesson, or move to **minimal coordinates** where constraints are eliminated and an ODE remains. Index reduction silently lets the position and velocity constraints **drift**, motivating the stabilization in the next lesson.

```mermaid
flowchart TB
  A[Index-3 DAE: M qdd + Phiq^T lam = Q, Phi=0] --> B[Differentiate Phi twice]
  B --> C[Index-1: solve KKT for qdd and lambda]
  C --> D[Integrate qdd -> drift in Phi and Phidot]
  A --> E[Or: minimal coordinates -> pure ODE]
```

```python
import numpy as np
# Index-3 -> index-1: append acceleration constraint Phiq qdd = gamma.
def kkt(M, Phiq, Q, gamma):
    z = np.zeros((Phiq.shape[0],)*2)
    K = np.block([[M, Phiq.T], [Phiq, z]])
    return np.linalg.solve(K, np.concatenate([Q, gamma]))
# condition number warns when constraints are near-redundant (rank loss)
M = np.diag([1.0, 1.0, 0.2]); Phiq = np.array([[1, 0, 0], [0, 1, 0.0]])
print("KKT cond:", np.linalg.cond(np.block([[M, Phiq.T],
      [Phiq, np.zeros((2, 2))]])))
```

**Next:** keeping the constraints satisfied during integration.
