
# Energy minimization algorithms

A raw structure usually sits high on the PES with bad contacts. **Energy
minimization (geometry optimization)** moves atoms downhill to the nearest local
minimum where $\nabla E \approx 0$. It does **not** cross barriers, so the result
depends on the starting point — minimization finds a *local*, not the global,
minimum.

The simplest method is **steepest descent**: step along the negative gradient,
$\mathbf{r}_{k+1} = \mathbf{r}_k - \alpha\,\nabla E(\mathbf{r}_k)$. It is robust far
from a minimum but zig-zags and converges slowly near one. **Conjugate gradient**
mixes in the previous direction to avoid that zig-zag. **Newton/quasi-Newton**
methods (e.g. **L-BFGS**) use curvature (the Hessian, or an approximation) for fast
quadratic convergence close to the minimum. A common recipe runs a few steepest-descent
steps first, then switches to conjugate gradient or L-BFGS.

```mermaid
flowchart LR
  START["Strained start structure"] --> SD["Steepest descent: robust, slow"]
  SD --> CG["Conjugate gradient: faster"]
  CG --> QN["Quasi-Newton / L-BFGS: curvature"]
  QN --> MIN["Local minimum, grad ~ 0"]
```

Convergence is judged by the **gradient norm (RMS force)** and energy change falling
below tolerances. A typical run shows the gradient decaying roughly exponentially as
iterations proceed:

```plot
{"title": "Minimization convergence", "xLabel": "iteration", "yLabel": "RMS gradient (relative)", "xRange": [0, 12], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "RMS force decaying to tolerance", "color": "#2563eb"}]}
```

**Next:** searching the full conformational landscape, not just one well.
