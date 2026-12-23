
# Dynamic and modal analysis

Time-dependent problems add a **mass matrix** $\mathbf{M}$ and **damping**
$\mathbf{C}$ to the equilibrium, giving the semi-discrete equation of motion:

$$\mathbf{M}\ddot{\mathbf{u}} + \mathbf{C}\dot{\mathbf{u}} + \mathbf{K}\mathbf{u}
= \mathbf{F}(t).$$

The undamped, unforced problem is the **generalised eigenvalue problem**
$\mathbf{K}\boldsymbol{\phi} = \omega^2 \mathbf{M}\boldsymbol{\phi}$, whose roots
are the **natural frequencies** $\omega_n$ and **mode shapes** $\boldsymbol{\phi}$.
Near a natural frequency a structure resonates — the dynamic amplification peaks:

```plot
{"title": "Frequency response: amplification vs frequency ratio", "xLabel": "frequency ratio r = omega/omega_n", "yLabel": "amplification factor", "xRange": [0, 3], "yRange": [0, 6], "grid": true, "functions": [{"expr": "1/sqrt((1-x^2)^2 + (0.2*x)^2)", "label": "FRF (damping = 0.1)", "color": "#2563eb"}]}
```

```python
import numpy as np
from scipy.linalg import eigh

# 3-DOF lumped-mass chain; natural frequencies via generalized eigenproblem
m, k = 1.0, 1000.0
M = m * np.eye(3)
K = k * np.array([[2.0, -1, 0], [-1, 2, -1], [0, -1, 1]])
w2, phi = eigh(K, M)            # K phi = w^2 M phi
wn = np.sqrt(w2)
print("natural frequencies (rad/s):", np.round(wn, 2))
print("frequencies (Hz):", np.round(wn / (2 * np.pi), 2))
```

For transient response we integrate in time with **Newmark-beta** or **HHT-alpha**
(implicit, unconditionally stable) or **central difference** (explicit, used for
crash/impact). Damping is often modelled as **Rayleigh** $\mathbf{C} = a\mathbf{M}
+ b\mathbf{K}$.

**Next:** trusting the answer — verification and validation.
