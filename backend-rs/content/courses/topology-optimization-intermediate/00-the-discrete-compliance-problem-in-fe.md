
# The discrete compliance problem in FE

In a finite-element setting the compliance objective has a clean per-element form.
Because each element shares the same reference stiffness $\mathbf{k}_0$ scaled by
its SIMP modulus, compliance separates as a sum:

$$c(\boldsymbol{\rho}) = \mathbf{u}^\top \mathbf{K}\,\mathbf{u}
= \sum_e \big(E_{\min} + \rho_e^{\,p}(E_0 - E_{\min})\big)\,\mathbf{u}_e^\top \mathbf{k}_0\,\mathbf{u}_e,$$

where $\mathbf{u}_e$ is the element displacement vector. The global stiffness is
assembled from these element contributions and then $\mathbf{K}\mathbf{u}=\mathbf{F}$
is solved (Cholesky for the symmetric positive-definite system).

```python
import numpy as np

def assemble_K(rho, edofMat, KE, p, Emin, E0, ndof):
    # SIMP element moduli
    E = Emin + rho**p * (E0 - Emin)
    K = np.zeros((ndof, ndof))
    for e, dofs in enumerate(edofMat):
        K[np.ix_(dofs, dofs)] += E[e] * KE   # KE = reference k0
    return K
```

```plot
{"title": "Element compliance contribution vs density", "xLabel": "density rho_e", "yLabel": "stiffness weight rho^p", "xRange": [0, 1], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x^3", "label": "rho^3", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  RE["rho_e"] --> EE["E_e = Emin + rho^p (E0-Emin)"]
  EE --> KE["k_e = E_e k0"]
  KE --> AS["Assemble global K"]
  AS --> SO["Solve K u = F"]
```

**Next:** the adjoint method for sensitivities.
