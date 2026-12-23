
# Convection-diffusion discretisation schemes

The transported scalar's **face value** must be interpolated from cell centroids.
The choice trades accuracy against stability. For the steady 1-D
convection-diffusion equation $\rho u\,d\phi/dx = \Gamma\,d^2\phi/dx^2$, the
local **Peclet number** $Pe = \rho u \Delta x/\Gamma$ measures convection vs
diffusion.

- **Central Differencing (CDS)** — second order, but oscillates (unbounded) for
  $|Pe|>2$.
- **First-order Upwind (UDS)** — takes the face value from the upstream cell;
  unconditionally bounded but adds **numerical (false) diffusion** that smears
  gradients.
- **Higher-order/bounded** — QUICK, linear-upwind, and TVD limiter schemes (e.g.
  van Leer, MUSCL) recover near-second-order accuracy while staying bounded.

```plot
{"title": "Numerical diffusion: upwind smears a step vs exact", "xLabel": "x", "yLabel": "phi", "xRange": [0, 6], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-3)))", "label": "upwind-smeared step", "color": "#dc2626"}]}
```

```python
import numpy as np

# 1-D convection-diffusion with first-order upwind (Pe-stable)
n, u, Gamma, dx = 20, 1.0, 0.02, 1.0/20
Pe = u*dx/Gamma
A = np.zeros((n, n)); b = np.zeros(n)
for i in range(1, n-1):
    A[i, i-1] = -(Gamma/dx + max(u, 0))      # upwind west
    A[i, i+1] = -(Gamma/dx + max(-u, 0))     # upwind east
    A[i, i]   = -(A[i, i-1] + A[i, i+1])
A[0, 0] = A[-1, -1] = 1.0; b[-1] = 1.0       # phi(0)=0, phi(L)=1
phi = np.linalg.solve(A, b)
print(f"cell Pe={Pe:.1f}, phi[5]={phi[5]:.3f}")
```

**Next:** when does the scheme blow up — stability and the CFL number.
