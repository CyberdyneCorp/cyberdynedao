
# Modal analysis and modal superposition

Collect the mode shapes as columns of a **modal matrix** $\boldsymbol\Phi$ and transform to **modal coordinates** $\mathbf x=\boldsymbol\Phi\,\mathbf q$. Pre-multiplying the equations by $\boldsymbol\Phi^{\!\top}$ and using orthogonality diagonalizes the system: each modal coordinate $q_i$ obeys an *independent* SDOF equation
$$\ddot q_i+2\zeta_i\omega_i\dot q_i+\omega_i^2 q_i=\frac{\boldsymbol\phi_i^{\!\top}\mathbf f}{\boldsymbol\phi_i^{\!\top}\mathbf M\boldsymbol\phi_i}.$$
So an $n$-DOF problem becomes $n$ uncoupled SDOF problems you already know how to solve, then you sum them: $\mathbf x(t)=\sum_i \boldsymbol\phi_i q_i(t)$. This **modal superposition** is the backbone of structural dynamics; in practice only the first handful of modes (truncation) dominate the response, making huge models tractable. Proportional (Rayleigh) damping $\mathbf C=\alpha\mathbf M+\beta\mathbf K$ keeps the modes uncoupled.

```mermaid
flowchart LR
  A[Coupled M C K] --> B[Eigen-solve -> modes]
  B --> C[x = Phi q : decouple]
  C --> D[Solve n SDOF qi]
  D --> E[Superpose x = sum phi_i q_i]
```

```python
import numpy as np
from scipy.linalg import eigh
M = np.array([[2.,0],[0,1.]]); K = np.array([[1800.,-800],[-800,800.]])
w2, Phi = eigh(K, M)
Mr = Phi.T @ M @ Phi                 # modal mass (diagonal ~ I if mass-normalized)
Kr = Phi.T @ K @ Phi                 # modal stiffness (diagonal = w^2)
print("modal mass diag:", np.diag(Mr).round(3))
print("modal stiffness diag:", np.diag(Kr).round(1))
```

**Next:** when the structure is a continuum, not lumped masses.
