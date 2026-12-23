
# Stress-constrained topology optimization

Minimum compliance gives stiff structures but says nothing about *strength*. Real
parts must keep the von Mises stress below the yield limit everywhere. Adding a
stress constraint per element is brutal for three reasons: the **singularity**
phenomenon (stress constraints vanish in void but block convergence to 0/1), the
**local** nature (millions of constraints), and **highly nonlinear** sensitivities.

The standard remedies: relax stress in low-density elements (the $\varepsilon$- or
qp-relaxation), then **aggregate** the many local constraints into a few global ones
with a **p-norm** or **KS** function that smoothly approximates the maximum:

$$\sigma_{\text{PN}} = \left(\sum_e \big(\sigma_e^{\text{vm}}\big)^{P}\right)^{1/P}
\;\xrightarrow[P\to\infty]{}\; \max_e \sigma_e^{\text{vm}}.$$

```python
import numpy as np

def p_norm_stress(sigma_vm, P=8.0):
    s = np.asarray(sigma_vm)
    return (np.sum(s**P))**(1.0/P)        # smooth max approximation
```

Larger $P$ tracks the true maximum more tightly but stiffens the optimisation:

```plot
{"title": "p-norm approaches the true max stress", "xLabel": "aggregation exponent P", "yLabel": "p-norm / true max", "xRange": [2, 20], "yRange": [1, 1.6], "grid": true, "functions": [{"expr": "1 + 0.8/x", "label": "tightens with P", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  VM["Local von Mises sigma_e"] --> RX["qp-relaxation in voids"]
  RX --> AG["Aggregate: p-norm / KS"]
  AG --> CN["Few global stress constraints"]
```

**Next:** manufacturing constraints and additive manufacturing.
