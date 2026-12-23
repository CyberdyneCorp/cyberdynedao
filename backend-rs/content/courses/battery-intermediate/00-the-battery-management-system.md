# The battery management system

A pack of cells is dangerous and dumb on its own. The **battery management
system (BMS)** is the electronics and firmware that makes it safe, accurate, and
long-lived. Its jobs:

- **Protect** - never let any cell exceed safe voltage, current, or temperature.
- **Monitor** - measure every cell's voltage, the pack current, and temperatures.
- **Estimate** - compute state of charge (SoC) and state of health (SoH).
- **Balance** - keep cells at matching charge (next lessons).
- **Communicate** - report to the charger, the vehicle, or the grid controller.

```mermaid
flowchart TB
  CELLS["cell stack"] --> AFE["analog front-end (AFE): cell V, current, temp"]
  AFE --> MCU["BMS controller (SoC/SoH, logic)"]
  MCU --> PROT["protection: contactors / FETs / fuse"]
  MCU --> BAL["balancing circuits"]
  MCU --> COMMS["comms: CAN / charger / host"]
  PROT --> PACK["pack terminals"]
```

## The analog front-end (AFE)

The **AFE** is the measurement chip(s) that sit across the cells. It must measure
each **series cell voltage** to millivolt accuracy (a tiny error wrecks SoC on a
flat LFP curve), measure **pack current** through a shunt or Hall sensor, and
read **temperatures** at several points. In a big pack the AFEs are
**daisy-chained** modules, each watching a dozen or so cells, reporting up to the
main controller.

## Protection: the safe operating area

The BMS keeps every cell inside its **safe operating area (SOA)** - a box in
voltage, current, and temperature. Cross a limit and it acts (warn, derate, or
open the contactors). The voltage window is hard-bounded:

```plot
{"title": "Protection window: allowed current vs cell voltage (slide derate temp)", "xLabel": "cell voltage (V)", "yLabel": "allowed current (A)", "xRange": [2.5, 4.4], "yRange": [0, 60], "grid": true, "controls": [{"name": "Tderate", "range": [0.5, 1], "value": 1, "label": "thermal derate factor"}], "functions": [{"expr": "Tderate*50*(x>3.0)*(x<4.2)", "label": "allowed current (cut at 3.0 and 4.2 V)"}]}
```

Inside the window full current is allowed; outside it the BMS clamps to zero.

## Where it lives

- **EV**: a master BMS plus slave AFE boards on each module, talking over CAN to
  the vehicle.
- **Laptop/phone**: a single "fuel gauge + protection" IC.
- **Grid storage**: a hierarchy - cell, module, rack, and site controllers.

```matlab
Vmin = 3.0; Vmax = 4.2; Imax = 50;     % SOA limits
vcell = 4.25;
allowed = Imax * (vcell > Vmin) * (vcell < Vmax);   % -> 0, over voltage
```

```python
Vmin, Vmax, Imax = 3.0, 4.2, 50        # SOA limits
vcell = 4.25
allowed = Imax * (vcell > Vmin) * (vcell < Vmax)    # -> 0, over voltage
```

> **Practical insight:** the BMS is a safety system first and a fuel gauge
> second. When in doubt it disconnects - an annoyed user is better than a fire.

**Next:** the headline number - how much charge is left.
