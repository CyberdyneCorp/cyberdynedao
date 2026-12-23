
# Computational modal analysis with FEA

For any real geometry, you discretize. **Finite-element analysis (FEA)** approximates the continuum with elements, assembling global $\mathbf M$ and $\mathbf K$ matrices, then solves the generalized eigenproblem $(\mathbf K-\omega^2\mathbf M)\boldsymbol\phi=0$ — exactly the multi-DOF machinery, now with thousands of DOFs. Tools: ANSYS, Abaqus, Nastran, or open stacks (FEniCS, CalculiX, scipy.sparse.linalg.eigsh for the lowest modes via shift-invert).

Two element classes for a beam: a 2-node Euler-Bernoulli element has a $4\times4$ stiffness with the famous $[12, 6L; \dots]$ pattern. The workflow: build elements, assemble, apply boundary constraints, solve a *sparse* eigenproblem for the lowest $k$ modes (the engineering-relevant ones), then validate against analytic or experimental frequencies (MAC, the modal assurance criterion).

```mermaid
flowchart LR
  G[CAD geometry] --> Me[Mesh elements]
  Me --> As[Assemble M, K]
  As --> Bc[Apply BCs]
  Bc --> Ei[Sparse eig: lowest k modes]
  Ei --> Va[Validate vs test: MAC]
```

```python
import numpy as np
from scipy.sparse.linalg import eigsh
from scipy.sparse import csr_matrix
# K, M assembled global sparse matrices (schematic)
n = 200
K = csr_matrix(np.diag(np.full(n, 2.0)) - np.diag(np.ones(n-1), 1) - np.diag(np.ones(n-1), -1))
M = csr_matrix(np.eye(n))
w2, phi = eigsh(K, k=4, M=M, sigma=0, which='LM')   # shift-invert, lowest 4
print("lowest 4 eigenvalues:", np.sqrt(np.abs(w2)).round(4))
```

**Next:** identifying and optimizing damping from data.
