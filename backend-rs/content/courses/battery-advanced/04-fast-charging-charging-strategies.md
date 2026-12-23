# Fast charging & charging strategies

Charging is where convenience, capacity, and lifetime collide. Push current in
too hard and you plate lithium, heat the cell, and age it fast; too gently and
the user waits. The strategy is an engineered compromise.

## CC-CV: the standard profile

The classic Li-ion charge is **constant current, then constant voltage**:

1. **CC phase** - hold a fixed current; the voltage climbs as SoC rises.
2. **CV phase** - once the voltage hits the limit (e.g. $4.2\,$V), hold that
   voltage; the current **tapers** exponentially as the cell fills.
3. **Termination** - stop when the taper current drops below a small threshold.

The CC phase does most of the work fast; the CV tail is slow (the last $20\%$
takes a disproportionate share of the time). Press Play to watch current and
voltage trade places:

```plot
{"title": "CC-CV charge: voltage rises (CC) then current tapers (CV), slide cutoff", "xLabel": "time (minutes)", "yLabel": "value (V or normalized A)", "xRange": [0, 90], "yRange": [0, 4.4], "grid": true, "controls": [{"name": "tcv", "range": [30, 60], "value": 45, "label": "CC->CV transition (min)"}], "animate": {"param": "t", "range": [0, 90], "label": "time (min)"}, "functions": [{"expr": "min(4.2, 3.3 + 0.9*(x/tcv))", "label": "voltage (V)", "color": "#2563eb"}, {"expr": "4.0*((x<tcv) + (x>=tcv)*exp(-(x-tcv)/12))", "label": "current (scaled)", "color": "#dc2626"}], "points": [{"xExpr": "t", "yExpr": "min(4.2, 3.3 + 0.9*(t/tcv))", "label": "V now", "color": "#2563eb", "size": 6, "trail": true}]}
```

## Multi-stage and adaptive fast charging

To go faster without wrecking the cell, modern chargers use **multi-stage**
(several decreasing CC steps) or **model-based** profiles that respect limits on
**voltage, temperature, and lithium-plating** in real time. The harder the charge,
the more it ages the cell - the core tradeoff:

```plot
{"title": "Faster charge ages faster: capacity loss vs charge C-rate (slide temp)", "xLabel": "charge C-rate", "yLabel": "capacity loss per 100 cycles (%)", "xRange": [0.2, 4], "yRange": [0, 12], "grid": true, "controls": [{"name": "Tf", "range": [0.8, 2.5], "value": 1, "label": "temperature stress factor"}], "functions": [{"expr": "Tf*(0.4 + 0.6*x*x)", "label": "fade per 100 cycles"}]}
```

## The plating limit

Below the plating threshold, lithium intercalates safely; above it (high current,
low temperature, high SoC), metallic lithium **plates** on the anode -
irreversible capacity loss and a safety hazard. This is why you **cannot** fast
charge a cold battery, and why charge current is **derated** as the cell fills.

```mermaid
flowchart LR
  START["start charge"] --> CC["CC: high current"]
  CC --> CHECK{"voltage at limit?"}
  CHECK -- no --> CC
  CHECK -- yes --> CV["CV: taper current"]
  CV --> TERM{"current < cutoff?"}
  TERM -- no --> CV
  TERM -- yes --> DONE["done"]
```

```matlab
Vlim = 4.2; Icc = 3.0; Iterm = 0.1; dt = 1; soc = 0.2;
% CC until Vlim, then CV taper (conceptual one-step)
v = ocv(soc) + Icc*R0;
if v < Vlim
    I = Icc;                       % CC phase
else
    I = max(Iterm, I*exp(-dt/30)); % CV taper
end
```

```python
import numpy as np
Vlim, Icc, Iterm, dt, soc = 4.2, 3.0, 0.1, 1, 0.2
v = ocv(soc) + Icc*R0
if v < Vlim:
    I = Icc                        # CC phase
else:
    I = max(Iterm, I*np.exp(-dt/30))  # CV taper
```

> **Practical insight:** the "10-80% in 18 minutes" you see on EVs is exactly the
> CC region; the last 20% is deliberately slow to protect the cell. Charge
> curves are shaped by temperature and SoC limits, not a single C-rate number.

**Next:** scaling all of this up to the grid.
