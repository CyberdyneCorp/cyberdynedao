
# Heaviside projection for crisp designs

Density filtering blurs boundaries into a grey band. **Heaviside projection** pushes
the filtered density $\tilde{\rho}$ toward 0 or 1 around a threshold $\eta$ using a
smoothed step with sharpness $\beta$:

$$\bar{\rho}_e = \frac{\tanh(\beta\eta) + \tanh\!\big(\beta(\tilde{\rho}_e - \eta)\big)}{\tanh(\beta\eta) + \tanh\!\big(\beta(1 - \eta)\big)}.$$

As $\beta \to \infty$ the projection approaches a true step, so the final design is
nearly black-and-white. In practice $\beta$ is **continued** (doubled every few
dozen iterations) so the problem stays smooth early and crisp late. Combining
filter + projection also enables **robust** formulations (eroded / intermediate /
dilated designs) that guarantee a minimum length scale.

```plot
{"title": "Heaviside projection (eta=0.5)", "xLabel": "filtered density rho-tilde", "yLabel": "projected rho-bar", "xRange": [0, 1], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x", "label": "beta=0 (no projection)", "color": "#2563eb"}, {"expr": "(1 + tan(2*(x - 0.5)) * 0) + 0*x", "label": "ref", "color": "#16a34a"}]}
```

```python
import numpy as np

def heaviside(rho_tilde, beta, eta=0.5):
    num = np.tanh(beta*eta) + np.tanh(beta*(rho_tilde - eta))
    den = np.tanh(beta*eta) + np.tanh(beta*(1 - eta))
    return num / den
```

```mermaid
flowchart LR
  RT["Filtered rho-tilde"] --> H["Heaviside beta, eta"]
  H --> RB["Projected rho-bar ~ 0/1"]
  RB --> CT["Continuation: increase beta"]
```

**Next:** check your understanding of the core methods.
