
# Receptor theory and spare receptors

Classical **occupancy theory** assumed response is proportional to occupancy, so
$EC_{50}$ would equal $K_d$. Experiments often disagree: maximal response is
reached when only a fraction of receptors are bound. These unused receptors are
**spare receptors** (a *receptor reserve*), and their consequence is that
$EC_{50} < K_d$ — the system is half-maximally activated below half occupancy.

The **operational (Black-Leff) model** captures this with a single transducer
parameter $\tau = \frac{R_{total}}{K_E}$, where $K_E$ is the occupancy giving
half-maximal effect. Response is:

$$E = \frac{E_{max} \cdot \tau \cdot [D]}{K_d + (1 + \tau)[D]}$$

A large $\tau$ means high efficiency, a large reserve, and an effect curve far
left of the binding curve. The reserve buffers responses against partial
receptor loss and lets low agonist concentrations act fast. It also explains why
**irreversible antagonists** first only shift the agonist curve (using up the
reserve) before they finally depress the maximum.

```plot
{"title": "Effect curve left-shifted by a receptor reserve", "xLabel": "log concentration", "yLabel": "fraction of maximum", "xRange": [0,10], "yRange": [0,1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-3)))", "label": "effect (with reserve)", "color": "#2563eb"}, {"expr": "1/(1+exp(-(x-5)))", "label": "occupancy", "color": "#dc2626"}]}
```

**Next:** one-compartment pharmacokinetics.
