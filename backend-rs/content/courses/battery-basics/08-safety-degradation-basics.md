# Safety & degradation basics

Batteries store a lot of energy in a small space, and they wear out. Two topics
no battery engineer can skip: **how they fail dangerously**, and **how they age**.

## Thermal runaway: the dangerous failure

If a cell gets too hot (from overcharge, a short, physical damage, or a
manufacturing defect), exothermic reactions start that generate **more heat**,
which speeds up the reactions - a self-reinforcing loop called **thermal
runaway**. Once it crosses a tipping point, the cell vents, ignites, and can
propagate to neighbours.

```mermaid
stateDiagram-v2
  [*] --> Normal
  Normal --> Heating: overcharge / short / damage
  Heating --> Runaway: temperature passes onset
  Heating --> Normal: cooling / protection trips
  Runaway --> Venting
  Venting --> Fire
```

The feedback is why a small overheat can run away: heat generation rises roughly
**exponentially** with temperature while cooling rises only **linearly** - past
the crossover, temperature climbs without bound:

```plot
{"title": "Thermal runaway: heat generation overtakes cooling (slide onset)", "xLabel": "cell temperature (C)", "yLabel": "heat rate (W)", "xRange": [20, 120], "yRange": [0, 60], "grid": true, "controls": [{"name": "onset", "range": [50, 90], "value": 70, "label": "reaction onset (C)"}], "functions": [{"expr": "2*exp((x-onset)/12)", "label": "heat generated (reactions)", "color": "#dc2626"}, {"expr": "0.4*(x-20)", "label": "heat removed (cooling)", "color": "#2563eb"}]}
```

The crossing point is the danger threshold: below it cooling wins; above it
generation wins and the cell runs away. **Protection** (the next courses) keeps
the cell far from this region: voltage/current/temperature limits, fuses, and
cell isolation.

## Aging: the slow failure

Even used gently, cells degrade. Two effects dominate:

- **Capacity fade** - the usable Ah shrinks (you store less). Driven by loss of
  cyclable lithium and active material.
- **Resistance growth** - $R_0$ rises (more sag, more heat, less power).

**Cycle life** is how many full charge-discharge cycles a cell survives before
capacity drops to a threshold (often $80\%$). Aging accelerates with **high
temperature**, **high SoC** (sitting full), **deep discharge**, and **high
C-rate**. Capacity fades roughly with the square root of cycles early on:

```plot
{"title": "Capacity fade vs cycles (slide fade rate)", "xLabel": "charge-discharge cycles", "yLabel": "remaining capacity (%)", "xRange": [0, 3000], "yRange": [60, 102], "grid": true, "controls": [{"name": "k", "range": [0.3, 1.5], "value": 0.7, "label": "fade rate"}], "functions": [{"expr": "100 - k*sqrt(x)", "label": "capacity (%)"}]}
```

```matlab
cap0 = 3.0;                       % Ah when new
cycles = 1000; k = 0.7;
cap_now = cap0*(1 - (k*sqrt(cycles))/100);   % faded capacity
soh = cap_now/cap0 * 100;                    % state of health (%)
```

```python
import numpy as np
cap0 = 3.0                        # Ah when new
cycles, k = 1000, 0.7
cap_now = cap0*(1 - (k*np.sqrt(cycles))/100) # faded capacity
soh = cap_now/cap0 * 100                     # state of health (%)
```

> **Practical insight:** to make a pack last, keep it **cool**, avoid sitting at
> $100\%$ or near empty, and limit fast charging. EVs deliberately hide the top
> and bottom few percent of the pack to extend life - the user never sees the
> full chemical range.

**Next:** simulate a real discharge curve from a cell model yourself.
