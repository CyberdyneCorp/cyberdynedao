# Renewable integration: inverters, the duck curve & grid codes

Solar and wind are transforming the grid, but they behave very differently from a
spinning turbine - which creates new engineering challenges.

## Grid-tied inverters

Solar panels and battery storage produce **DC**; wind turbines produce variable-
frequency AC. A power-electronic **inverter** converts to grid-synchronized AC,
matching frequency and phase precisely. Unlike a generator, an inverter has
**no rotating mass**, so it provides **no natural inertia** - the grid's shock
absorber - unless programmed to mimic it (**grid-forming** / synthetic inertia).

## Intermittency

Renewable output swings with weather and time of day. A passing cloud can drop a
solar farm's output sharply in seconds; wind ramps over hours. The grid must hold
fast-responding reserves (batteries, gas peakers, hydro) to fill the gaps.

## The duck curve

As rooftop solar grows, midday **net load** (demand minus solar) plunges, then
soars at sunset as solar fades and people come home - a curve shaped like a duck.
Slide the solar penetration and watch the belly deepen and the evening ramp
steepen:

```plot
{"title": "The duck curve: net load = demand - solar (slide solar level)", "xLabel": "hour of day", "yLabel": "net load (GW)", "xRange": [0, 24], "yRange": [0, 30], "grid": true, "controls": [{"name": "solar", "range": [0, 18], "value": 10, "label": "peak solar (GW)"}], "functions": [{"expr": "18 + 7*sin(rad((x-9)*15)) - solar*max(0, sin(rad((x-6)*15)))", "label": "net load"}]}
```

The steep evening **ramp** stresses dispatchable generation, and midday surplus can
force solar **curtailment** or even negative prices.

## Grid codes

To keep the system stable as inverters multiply, **grid codes** require renewable
plants to behave like good grid citizens:

- **Fault ride-through** - stay connected through brief voltage dips (don't all
  trip at once and crash frequency).
- **Frequency/voltage support** - curtail on over-frequency, supply reactive power.
- **Ramp-rate limits** and forecasting obligations.

```mermaid
flowchart LR
  PV["solar DC"] --> INV["grid-tied inverter"]
  WIND["wind variable AC"] --> CONV["AC-DC-AC converter"]
  INV --> GRID["synchronized AC grid"]
  CONV --> GRID
  BATT["battery"] --> INV
```

## Real-world example

California's grid operator publishes the duck curve to justify massive **battery
storage** that soaks up midday solar and discharges into the evening ramp. Modern
solar/wind plants must pass grid-code fault-ride-through tests before connection,
and **grid-forming** batteries are being deployed to restore the inertia that
retiring coal and gas plants used to provide.

```matlab
hour = 0:0.5:24; demand = 18 + 7*sin((hour-9)*15*pi/180);
solar = 10*max(0, sin((hour-6)*15*pi/180));
net_load = demand - solar;         % the duck
```

```python
import numpy as np
hour = np.arange(0, 24, 0.5)
demand = 18 + 7*np.sin((hour-9)*15*np.pi/180)
solar = 10*np.maximum(0, np.sin((hour-6)*15*np.pi/180))
net_load = demand - solar          # the duck
```

**Next:** moving bulk power with electronics - HVDC and FACTS.
