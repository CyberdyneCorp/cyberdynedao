# Applications & the throughline

Everything in this track - cells, models, the BMS, estimation, thermal, charging,
and systems - comes together differently depending on **what the battery is for**.
The same physics, three very different sets of priorities.

## Electric vehicles (EV)

The headline application. An EV pack balances **energy** (range), **power**
(acceleration and fast charge), **safety**, and **life** (warranty), in a
weight- and volume-constrained box.

- **Chemistry:** NMC/NCA for range, LFP for cost/safety/longevity.
- **BMS:** master + module AFEs over CAN, EKF SoC, continuous SoH for range
  display and warranty.
- **Thermal:** liquid cooling, winter pre-heating before fast charge.
- **Charging:** CC-CV with aggressive but plating-aware fast-charge profiles.

## Grid and stationary storage

Weight is free, cycles are everything.

- **Chemistry:** LFP (and flow, sodium-ion) - cost, cycle life, safety over
  density.
- **BMS:** hierarchical (cell/module/rack/site), active balancing on premium
  systems.
- **Use:** peak shaving, frequency regulation, renewable firming, backup.
- **Economics:** round-trip efficiency and levelized cost dominate decisions.

## Portable and consumer

Energy density per gram and per dollar, plus safety in your pocket.

- **Chemistry:** high-energy Li-ion (LCO/NMC).
- **BMS:** a single fuel-gauge + protection IC; passive balancing.
- **Use:** phones, laptops, tools, wearables, drones.

```mermaid
flowchart TB
  PHYS["same physics: cells, models, BMS, estimation, thermal"]
  PHYS --> EV["EV: energy + power + safety + life, liquid-cooled"]
  PHYS --> GRID["grid: cost + cycles + RTE, LFP/flow"]
  PHYS --> PORT["portable: energy density, single-IC BMS"]
```

## The cost-per-cycle throughline

One number ties the field together: the **effective cost of stored energy over
the life of the pack** - capital cost spread across all the energy it will ever
deliver. Longer cycle life and higher round-trip efficiency both drive it down,
which is why grid and EV makers obsess over them. Slide cycle life to see cost
per delivered kWh fall:

```plot
{"title": "Lifetime cost per delivered kWh vs cycle life (slide pack price)", "xLabel": "cycle life (cycles)", "yLabel": "cost per delivered kWh ($)", "xRange": [500, 8000], "yRange": [0, 0.6], "grid": true, "controls": [{"name": "price", "range": [100, 400], "value": 200, "label": "pack price ($/kWh)"}], "functions": [{"expr": "price/(x*0.9)", "label": "cost / (cycles * RTE)"}]}
```

More cycles and better efficiency turn an expensive pack into cheap delivered
energy - the economic engine behind the whole transition to storage.

## The throughline, stated plainly

A battery is **stored chemical energy** released as current, described by a
**model** (OCV + resistance + dynamics), kept safe and accurate by a **BMS** that
**estimates** SoC/SoH and **manages** temperature, charged by a **strategy** that
trades speed for life, and scaled into **systems** from a phone to the grid. The
chemistry and the scale change; the engineering - model it, estimate it, protect
it, cool it, and account for its life - does not.

**Next:** the final check.
