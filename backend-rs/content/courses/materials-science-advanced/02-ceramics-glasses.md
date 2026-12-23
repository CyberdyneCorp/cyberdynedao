
# Ceramics & glasses

Ceramics are ionic/covalent compounds — oxides, carbides, nitrides. Their strong,
directional, non-metallic bonds make them **hard, stiff, refractory and
chemically inert**, but **brittle**: with no easy dislocation glide, they cannot
relieve a crack tip by plastic flow.

The defining consequence is **flaw-controlled strength**. A ceramic fails from
its largest pre-existing flaw, so strength is **statistical**, not deterministic,
and is described by the **Weibull distribution**:

$$P_f = 1 - \exp\!\left[-\left(\frac{\sigma}{\sigma_0}\right)^m\right],$$

where $m$ is the **Weibull modulus** (higher $m$ = less scatter, more reliable).
Sweep applied stress and watch failure probability rise steeply for a ceramic
($m \approx 10$):

```plot
{"title": "Weibull failure probability vs stress (m = 10)", "xLabel": "stress / sigma_0", "yLabel": "probability of failure P_f", "xRange": [0, 1.6], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "1 - exp(-(x)^10)", "label": "P_f = 1 - exp(-(s/s0)^m)", "color": "#dc2626"}]}
```

**Glasses** are **amorphous** (no long-range order); below the **glass transition**
$T_g$ they are rigid, above it they flow. Toughening strategies — transformation
toughening in zirconia, fibre/whisker reinforcement, residual surface compression
in tempered glass — all aim to blunt or close cracks.

```python
import numpy as np
sigma = np.array([200., 250., 300., 350.])    # MPa
s0, m = 300.0, 10.0
Pf = 1 - np.exp(-(sigma/s0)**m)
for s, p in zip(sigma, Pf):
    print(f"sigma = {s:5.0f} MPa  ->  P_f = {p:.3f}")
# fit m by linear regression of ln(ln(1/(1-Pf))) vs ln(sigma)
```

**Next:** the light, chain-based, time-dependent class — polymers.
