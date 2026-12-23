
# Digital twins and ML for predictive maintenance

A modern machine element is designed once but *monitored* for life. A **digital
twin** is a calibrated physics model (often a reduced-order or FEA surrogate) fed
live sensor data — vibration, temperature, strain — to estimate the part's true
state and **remaining useful life (RUL)**.

The workflow couples a fast **ML surrogate** (trained on FEA/test data) for
real-time stress prediction with a damage model (Miner's rule, Paris' law) that
accumulates fatigue from the measured load history:

$$D = \sum_i \frac{n_i}{N_i} \le 1 \quad\text{(Palmgren-Miner)}.$$

```python
import numpy as np

# Rainflow-counted load blocks -> Miner damage and remaining life
cycles = np.array([2.0e5, 5.0e4, 1.0e4])      # counted cycles n_i
Nf     = np.array([2.0e6, 6.0e5, 9.0e4])      # life at each amplitude
D = np.sum(cycles/Nf)
RUL_fraction = (1.0 - D)/ (D)                  # blocks remaining at this rate
print(f"accumulated damage D = {D:.3f}")
print(f"remaining life ~ {RUL_fraction:.1f} more equivalent blocks")
```

```plot
{"title": "Predicted remaining useful life decaying with usage", "xLabel": "operating time (kh)", "yLabel": "remaining useful life (fraction)", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.25*x)", "label": "RUL ~ exp(-lambda t)", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  S["Sensors: vibration, strain"] --> SUR["ML surrogate -> stress"]
  SUR --> DM["Damage model (Miner / Paris)"]
  DM --> RUL["Remaining useful life"]
  RUL --> MAINT["Schedule maintenance"]
  MAINT --> S
```

This closes the loop from design through operation: machine elements become
condition-monitored, self-reporting components in a connected, optimized system.

**Next:** you have completed the Machine Design & Elements track.
