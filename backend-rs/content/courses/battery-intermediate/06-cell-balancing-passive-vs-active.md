# Cell balancing: passive vs active

Cells in series should hold the same charge, but they never quite do.
Manufacturing spread, temperature differences across the pack, and uneven aging
make them **drift apart**. Because series cells share the same current, the
**weakest cell** decides when charging stops (it hits the upper limit first) and
when discharging stops (it hits the lower limit first) - so an unbalanced pack
**wastes capacity** and risks over-stressing the outlier.

## Why a pack drifts

```mermaid
flowchart LR
  SPREAD["manufacturing spread"] --> DRIFT["cells drift apart"]
  TEMP["temperature gradient across pack"] --> DRIFT
  AGE["uneven aging / self-discharge"] --> DRIFT
  DRIFT --> WEAK["weakest cell limits the whole pack"]
```

## Passive balancing (bleed the strong)

Each cell gets a resistor and a switch. The BMS turns on the resistor across the
**fullest** cells, **burning off** their excess as heat until the laggards catch
up. Simple and cheap (it dominates EVs and most products), but it **wastes
energy** and only equalises during charge. Watch the high cells bleed down to the
pack average over time:

```plot
{"title": "Passive balancing bleeds the high cells to the average (slide bleed rate)", "xLabel": "time (minutes)", "yLabel": "cell voltage above average (mV)", "xRange": [0, 120], "yRange": [-5, 45], "grid": true, "controls": [{"name": "rate", "range": [0.01, 0.08], "value": 0.03, "label": "bleed rate (1/min)"}], "functions": [{"expr": "40*exp(-rate*x)", "label": "high cell", "color": "#dc2626"}, {"expr": "20*exp(-rate*x)", "label": "mid cell", "color": "#f59e0b"}]}
```

## Active balancing (move charge)

Instead of burning energy, **active balancing** **transfers** charge from full
cells to empty ones using capacitors, inductors, or DC-DC converters. It is far
more efficient and works while discharging too - but it is more complex and
costly. Reserved for large, high-value packs (grid storage, some EVs).

| | Passive | Active |
|--|---------|--------|
| Method | bleed excess as heat | move charge between cells |
| Efficiency | low (wastes energy) | high |
| Cost / complexity | low | higher |
| When | mostly during charge | charge and discharge |
| Typical use | EVs, consumer packs | grid, premium EVs |

```matlab
vcells = [3.95 4.02 3.98 4.10];        % series cells (V)
vavg = mean(vcells);
bleed = vcells > (vavg + 0.02);        % turn on resistor where above avg+20mV
```

```python
import numpy as np
vcells = np.array([3.95, 4.02, 3.98, 4.10])   # series cells (V)
vavg = vcells.mean()
bleed = vcells > (vavg + 0.02)                  # bleed cells above avg+20 mV
```

> **Practical insight:** balancing fixes **charge** mismatch, not **capacity**
> mismatch - it cannot make a worn cell hold more. The usable pack capacity is
> still set by the weakest cell, which is why cell **matching** at manufacture and
> good thermal uniformity matter as much as the balancer.

**Next:** scaling one cell up into a real pack.
