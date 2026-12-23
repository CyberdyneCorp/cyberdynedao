
# Polymers & viscoelasticity

Polymers are long covalent chains held to one another by weak secondary bonds.
That architecture makes them light, cheap and tough but **time- and
temperature-dependent**. They divide into:

- **Thermoplastics** — chains slide on heating, remeltable (PE, PP, nylon).
- **Thermosets** — cross-linked networks, set permanently (epoxy).
- **Elastomers** — lightly cross-linked, huge reversible strains (rubber).

The defining behaviour is **viscoelasticity** — part elastic (spring), part
viscous (dashpot). Under a held load they **creep**; under a held strain they
**stress-relax**. The simple **Maxwell model** (spring + dashpot in series)
predicts exponential stress relaxation with a characteristic time
$\tau = \eta/E$:

$$\sigma(t) = \sigma_0\,e^{-t/\tau}.$$

```plot
{"title": "Maxwell stress relaxation (tau = 1)", "xLabel": "time t (units of tau)", "yLabel": "normalised stress sigma/sigma_0", "xRange": [0, 6], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "exp(-x)", "label": "sigma(t) = sigma_0 e^(-t/tau)", "color": "#2563eb"}]}
```

Behaviour also pivots at the **glass transition** $T_g$: below it a thermoplastic
is glassy and stiff, above it rubbery. The **time-temperature superposition**
(WLF) principle lets short high-temperature tests predict long-term behaviour.

```python
import numpy as np
E0, eta = 2.0e3, 2.0e3*10      # MPa, MPa*s -> tau = 10 s
tau = eta / E0
t   = np.array([0, 5, 10, 20, 40.])
sig = 1.0 * np.exp(-t/tau)     # normalised relaxation
for ti, si in zip(t, sig):
    print(f"t={ti:5.0f}s  sigma/sigma0 = {si:.3f}")
```

**Next:** engineering two materials into one — composites.
