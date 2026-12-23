# What is power electronics? A short history

**Power electronics** is the art of converting and controlling electrical energy
**efficiently** - using semiconductor **switches** rather than resistive
elements that waste energy as heat. It sits between the power source and the
load in almost everything: phone chargers, laptops, EVs, solar inverters, data
centers, and the grid itself.

## The four conversions

```mermaid
flowchart LR
  ACDC["AC -> DC (rectifier)"]
  DCDC["DC -> DC (converter)"]
  DCAC["DC -> AC (inverter)"]
  ACAC["AC -> AC (cycloconverter / matrix)"]
```

A laptop charger is **AC->DC** then **DC->DC**; a solar system is **DC->AC**; a
variable-speed motor drive is **AC->DC->AC**.

## Why switching, not linear

A linear regulator drops voltage across a transistor as **heat**: dropping 12 V
to 5 V at 2 A wastes 14 W. A switching converter instead toggles a switch fully
**on** (low voltage across it) or fully **off** (no current through it) - both
low-loss states - and uses an inductor and capacitor to deliver a smooth output.
Efficiencies of **90-98%** are routine. Compare:

```plot
{"title": "Efficiency vs output voltage (from a 12 V input)", "xLabel": "output voltage (V)", "yLabel": "efficiency", "xRange": [1, 11], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "x/12", "label": "linear regulator (Vout/Vin)", "color": "#dc2626"}, {"expr": "0.93", "label": "switching converter (~flat)", "color": "#16a34a"}]}
```

The linear regulator's efficiency *is* the voltage ratio; the switcher stays
high regardless. That gap is the whole reason power electronics exists.

## A short history

- **1900s-1940s - mercury-arc valves** rectify high power for railways and
  industry: big, fragile glass tubes.
- **1947 - the transistor**, then **1957 - the thyristor (SCR)** from GE: the
  first solid-state controllable power switch, ruling high-power AC control for
  decades.
- **1970s - the power MOSFET**: fast, voltage-controlled, easy to drive - it made
  high-frequency switching converters practical.
- **1980s - the IGBT** marries MOSFET drive with bipolar current handling for
  medium/high power (motor drives, EVs).
- **2010s - wide-bandgap (SiC, GaN)**: higher frequency, efficiency, and
  temperature - shrinking chargers and boosting EV range (Advanced course).

> **The throughline of the whole field:** switch fast between fully-on and
> fully-off, filter the result with L and C, and control the **duty cycle** to
> set the output - while managing the heat. Everything else is detail.

**Next:** the switches themselves.
