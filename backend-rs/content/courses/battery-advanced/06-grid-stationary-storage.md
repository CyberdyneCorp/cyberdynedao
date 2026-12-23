# Grid & stationary storage

Move from one device to the **power grid** and batteries become infrastructure.
A grid-scale **battery energy storage system (BESS)** is thousands of cells in
racks, with site-level BMS, inverters, and cooling - sized in **MWh** and **MW**.

## What it does for the grid

| Service | Time scale | What it does |
|---------|-----------|--------------|
| **Peak shaving** | hours | charge when demand/price is low, discharge at peak |
| **Frequency regulation** | seconds | inject/absorb power to hold grid frequency at 50/60 Hz |
| **Renewable firming** | minutes-hours | smooth solar/wind so the output is dispatchable |
| **Backup / black start** | minutes-hours | ride through outages, restart the grid |

## Peak shaving

The battery flattens the demand curve: it **charges** during cheap off-peak
hours and **discharges** to cover the daily peak, cutting the costly peak draw.
Slide the battery power and watch the peak get clipped:

```plot
{"title": "Peak shaving: battery clips the daily demand peak (slide battery power)", "xLabel": "hour of day", "yLabel": "grid demand (MW)", "xRange": [0, 24], "yRange": [0, 12], "grid": true, "controls": [{"name": "Pbatt", "range": [0, 4], "value": 2, "label": "battery power (MW)"}], "functions": [{"expr": "6 + 4*exp(-(x-18)*(x-18)/8)", "label": "raw demand", "color": "#94a3b8"}, {"expr": "6 + 4*exp(-(x-18)*(x-18)/8) - Pbatt*exp(-(x-18)*(x-18)/8)", "label": "with battery", "color": "#16a34a"}]}
```

## Frequency regulation

Grid frequency rises when generation exceeds load and falls when load exceeds
generation. A BESS responds in **milliseconds** - far faster than a gas turbine -
charging or discharging proportionally to the frequency error to pull it back to
nominal. Batteries excel here precisely because they are fast and bidirectional.

```mermaid
flowchart LR
  GRID["grid frequency"] --> ERR["error = f - 60 Hz"]
  ERR --> CTRL["droop controller"]
  CTRL --> BESS["BESS charges or discharges"]
  BESS --> GRID
```

## Economics and round-trip efficiency

A BESS earns money on the **spread** (buy cheap energy, sell expensive) and on
**ancillary services** (regulation). Every cycle loses energy to inefficiency -
**round-trip efficiency** (RTE), typically $85$-$95\%$ - and to degradation, so
operators model the **levelized cost of storage** carefully. LFP dominates here:
cheap, safe, and long-lived matter more than energy density when the battery
sits in a field.

```matlab
buy = 30; sell = 120; rte = 0.88;      % $/MWh, round-trip efficiency
profit_per_MWh = sell*rte - buy;       % spread after losses
```

```python
buy, sell, rte = 30, 120, 0.88         # $/MWh, round-trip efficiency
profit_per_MWh = sell*rte - buy        # spread after losses
```

> **Practical insight:** grid storage flips the priorities of consumer
> electronics. Nobody carries it, so energy density barely matters; what matters
> is cost per kWh, cycle life, round-trip efficiency, and safety. That is why the
> grid runs on LFP (and increasingly on flow and other long-duration tech).

**Next:** what happens at end of life, and what might replace lithium.
