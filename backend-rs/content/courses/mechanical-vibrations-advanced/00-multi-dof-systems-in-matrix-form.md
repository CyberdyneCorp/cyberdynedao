
# Multi-DOF systems in matrix form

Real structures have many coordinates. For $n$ DOFs, Newton's law (or Lagrange's equations) yields a coupled set written compactly as
$$\mathbf M\ddot{\mathbf x}+\mathbf C\dot{\mathbf x}+\mathbf K\mathbf x=\mathbf f(t),$$
with the **mass matrix** $\mathbf M$, **damping matrix** $\mathbf C$ and **stiffness matrix** $\mathbf K$ ($n\times n$, symmetric for conservative coupling). For a 2-mass chain $m_1\,$–$\,k_1\,$–$\,m_2\,$–$\,k_2$, the off-diagonal $-k_2$ terms express that the masses share a spring — they are **coupled**.

Assembling $\mathbf K$ from element stiffnesses is exactly how finite-element models are built: each spring/element contributes a small stiffness pattern that is summed into the global matrix. Coupling is what makes the free response a mixture of several frequencies rather than one clean sinusoid.

```mermaid
flowchart LR
  W1[Wall] -->|k1| M1[m1] -->|k2| M2[m2]
  M1 --> EQ[M xdd + K x = 0]
  M2 --> EQ
```

```python
import numpy as np
m1, m2, k1, k2 = 2.0, 1.0, 1000.0, 800.0
M = np.array([[m1, 0],[0, m2]])
K = np.array([[k1+k2, -k2],[-k2, k2]])
print("M=\n", M, "\nK=\n", K)
```

**Next:** solving the eigenvalue problem for natural frequencies.
