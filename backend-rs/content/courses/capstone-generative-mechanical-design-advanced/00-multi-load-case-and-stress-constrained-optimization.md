
# Multi-load-case and stress-constrained optimization

Real brackets see several load cases — static, braking, vibration — and the part
must survive all of them. The standard trick is a **weighted compliance**
objective summing each case's compliance:

$$\min_x\; \sum_{i} w_i\, U_i^\top K(x)\, U_i,\qquad \sum_i w_i = 1$$

Each case needs its own FEA solve per iteration, so cost scales with the number of
cases. Weighting trades stiffness across scenarios.

Stiffness design alone can leave hidden stress hot-spots, so the frontier is
**stress-constrained** topology optimization. It is hard for three reasons:

- **Local nature** — a stress limit applies at every element, so there are
  thousands of constraints.
- **Singularity** — vanishing-density elements have ill-defined stress; an
  *epsilon-relaxation* of the stress measure is required.
- **Non-linearity** — stress is far more sensitive to density changes than
  compliance.

Constraint **aggregation** (a $p$-norm or KS function) collapses the many local
constraints into a few global ones for tractable gradients:

$$\sigma_{PN} = \Big(\sum_e \sigma_e^{\,P}\Big)^{1/P} \;\xrightarrow{P\to\infty}\; \max_e \sigma_e$$

```python
import numpy as np

def p_norm_stress(sigma, P=8):
    # Aggregate element von Mises stresses into a smooth max surrogate.
    sigma = np.asarray(sigma, float)
    return (np.sum(sigma**P))**(1.0/P)

s = [120, 180, 240, 90]
print("p-norm:", round(p_norm_stress(s), 1), " true max:", max(s))
```

Larger $P$ approximates the true max but stiffens the optimization; practitioners
ramp $P$ during the run.

**Next:** replacing slow FEA with ML surrogates.
