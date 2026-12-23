
# BAR, MBAR and convergence

Raw Zwanzig averaging wastes data because it uses only forward (or only
backward) sampling. The **Bennett Acceptance Ratio (BAR)** combines forward and
reverse work between two states to give the minimum-variance estimate, solving a
self-consistent equation for $\Delta G$. **MBAR** (multistate BAR) generalises
this to *all* windows simultaneously, extracting the most information from the
full dataset and providing rigorous error bars.

```mermaid
flowchart LR
  F["Forward samples (i→i+1)"] --> BAR["BAR / MBAR self-consistent solve"]
  R["Reverse samples (i+1→i)"] --> BAR
  BAR --> G["ΔG + statistical uncertainty"]
```

Convergence must be checked, not assumed. The statistical error of a free-energy
estimate falls roughly as $1/\sqrt{N}$ with the number of **uncorrelated**
samples, so doubling accuracy costs four times the simulation:

```plot
{"title": "Free-energy error vs sampling time", "xLabel": "simulation length (ns)", "yLabel": "error (kcal/mol)", "xRange": [1, 50], "yRange": [0, 2], "grid": true, "functions": [{"expr": "2/sqrt(x)", "label": "error ∝ 1/√N", "color": "#dc2626"}]}
```

Diagnostics include the BAR/MBAR **overlap matrix**, hysteresis between forward
and reverse estimates, and block-averaging of $\partial H/\partial\lambda$. Poor
overlap signals that more windows or longer sampling are needed.

**Next:** computing absolute binding free energies.
