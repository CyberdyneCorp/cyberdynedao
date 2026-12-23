
# The eigenvalue problem and mode shapes

Seek synchronous free motion $\mathbf x=\boldsymbol\phi\,e^{i\omega t}$ in $\mathbf M\ddot{\mathbf x}+\mathbf K\mathbf x=0$. This gives the **generalized eigenvalue problem**
$$(\mathbf K-\omega^2\mathbf M)\boldsymbol\phi=0,$$
with non-trivial solutions when $\det(\mathbf K-\omega^2\mathbf M)=0$. The $n$ roots $\omega_i^2$ are the **natural frequencies**; each eigenvector $\boldsymbol\phi_i$ is the corresponding **mode shape** — the relative deformation pattern when the structure rings at $\omega_i$. Mode 1 is usually the lowest, smoothest shape; higher modes have more nodes.

Mode shapes are **orthogonal** with respect to both $\mathbf M$ and $\mathbf K$: $\boldsymbol\phi_i^{\!\top}\mathbf M\boldsymbol\phi_j=0$ for $i\neq j$. That orthogonality is the key that decouples the system in the next lesson.

```plot
{"title": "First two mode shapes of a fixed-free beam", "xLabel": "x / L", "yLabel": "phi(x)", "xRange": [0,1], "yRange": [-1.5,1.5], "grid": true, "functions": [{"expr": "1 - cos(1.5708*x)", "label": "mode 1", "color": "#2563eb"}, {"expr": "1 - cos(4.712*x)", "label": "mode 2", "color": "#dc2626"}]}
```

```python
import numpy as np
from scipy.linalg import eigh
M = np.array([[2.,0],[0,1.]]); K = np.array([[1800.,-800],[-800,800.]])
w2, phi = eigh(K, M)                 # generalized eigenproblem
print("natural freqs (rad/s):", np.sqrt(w2))
print("mode shapes (cols):\n", phi)
```

**Next:** using modes to decouple and solve the response.
