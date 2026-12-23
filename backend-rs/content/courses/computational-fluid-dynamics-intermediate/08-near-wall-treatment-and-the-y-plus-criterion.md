
# Near-wall treatment and the y-plus criterion

Steep gradients in the boundary layer make near-wall meshing decisive. The
dimensionless wall distance is

$$y^+ = \frac{u_\tau\,y}{\nu},\qquad u_\tau=\sqrt{\tau_w/\rho},$$

where $u_\tau$ is the friction velocity, $y$ the first-cell centroid distance and
$\tau_w$ the wall shear stress. The boundary layer has three zones: the **viscous
sublayer** ($y^+\lesssim5$, $u^+=y^+$), the **buffer layer** ($5<y^+<30$) and the
**log-law region** ($30\lesssim y^+\lesssim 300$, $u^+=\tfrac1\kappa\ln y^+ + B$).

Two strategies:

- **Wall-resolved** — put the first cell in the viscous sublayer, $y^+\approx1$.
  Needed for accurate heat transfer and separation; many prism layers.
- **Wall functions** — bridge the near-wall zone analytically with the first cell
  in the log layer, $30<y^+<300$. Cheaper, fine for attached high-Re flows.

Landing in the buffer layer ($5<y^+<30$) is the worst case — neither model
applies well.

```plot
{"title": "Law of the wall: u+ vs log10(y+)", "xLabel": "log10(y+)", "yLabel": "u+", "xRange": [0, 3], "yRange": [0, 20], "grid": true, "functions": [{"expr": "2.5*log(exp(log(10)*x)) + 5.0", "label": "log law u+ = (1/k) ln y+ + B", "color": "#2563eb"}]}
```

```python
import numpy as np

# First-cell height for a target y+ on a flat plate
rho, mu, U, L = 1.2, 1.8e-5, 30.0, 1.0
Re_L = rho*U*L/mu
Cf = 0.058*Re_L**-0.2              # turbulent flat-plate estimate
tau_w = 0.5*Cf*rho*U**2
u_tau = np.sqrt(tau_w/rho)
y_target = 1.0                    # y+ = 1
y1 = y_target*mu/(rho*u_tau)
print(f"u_tau={u_tau:.3f} m/s, first cell y={y1*1e6:.1f} um for y+=1")
```

**Next:** marching in time for unsteady CFD.
