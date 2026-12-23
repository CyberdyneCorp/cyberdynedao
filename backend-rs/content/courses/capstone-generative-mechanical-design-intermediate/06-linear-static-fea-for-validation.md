
# Linear static FEA for validation

An optimized layout is only a *candidate*; you confirm it with a proper
**finite-element analysis**. Linear static FEA assembles the global system

$$K\,U = F$$

from element stiffness matrices, applies displacement boundary conditions, solves
for nodal displacements $U$, then recovers element strains and stresses. The
assumptions — linear elasticity, small deflections, no contact — must actually
hold for the result to be trustworthy.

```mermaid
flowchart TB
  GEO["Geometry + mesh"] --> KE["Element matrices k_e"]
  KE --> ASM["Assemble global K"]
  ASM --> BC["Apply loads F + supports"]
  BC --> SOLVE["Solve K*U = F"]
  SOLVE --> POST["Recover stress, strain, deflection"]
  POST --> CHK["Check vs requirements"]
```

A minimal 1D bar example shows the assembly and solve pattern that scales to 3D
solids:

```python
import numpy as np

# Two axial bar elements, node 0 fixed, force P at the free end.
E, A, L = 70e3, 50.0, 100.0      # MPa, mm^2, mm
k = E * A / L
K = np.array([[ k, -k,  0],
              [-k, 2*k, -k],
              [ 0, -k,  k]])
F = np.array([0.0, 0.0, 1000.0]) # N at the tip
free = [1, 2]                    # node 0 is fixed
U = np.zeros(3)
U[free] = np.linalg.solve(K[np.ix_(free, free)], F[free])
print("tip deflection (mm):", U[2])
```

Compare the FEA tip deflection against the hand check $\delta = PL/(AE)$ per bar:
agreement validates your model before you trust a complex part.

**Next:** mesh convergence — making the numbers reliable.
