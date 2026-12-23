# Capacity factor & LCOE intuition

Two numbers let you compare any power source on a level field.

**Capacity factor (CF).** A plant rarely runs flat out. The capacity factor is

$$\mathrm{CF} = \frac{\text{energy actually produced}}{\text{rated power} \times \text{hours}}.$$

A 100 kW solar array that yields the energy of 20 kW running continuously has a
CF of 20%. Typical values: rooftop solar 15–25%, onshore wind 30–45%, offshore
wind 45–55%, nuclear 90%+. Low CF is not "bad" — it is just *why* a 1 kW solar
panel and a 1 kW gas turbine are not the same asset.

**Levelised cost of electricity (LCOE).** The lifetime cost of a plant divided by
the lifetime energy it makes — the price per kWh that breaks even:

$$\mathrm{LCOE} = \frac{\text{total lifetime cost (build + run)}}{\text{total lifetime energy}}.$$

Renewables have **high upfront cost, near-zero fuel cost**; fossil plants are the
reverse. Because the denominator scales with the capacity factor, LCOE falls as
CF rises — siting a wind farm where it is windy matters as much as the turbine
price. The plot shows LCOE dropping as a fixed-cost asset earns over more energy
(higher CF):

```plot
{"title": "LCOE falls as the capacity factor rises", "xLabel": "capacity factor (%)", "yLabel": "relative LCOE", "xRange": [10, 60], "yRange": [0, 6], "functions": [{"expr": "60/x", "label": "LCOE ∝ 1 / CF", "color": "#dc2626"}], "points": [{"x": 20, "y": 3, "label": "rooftop solar", "color": "#f59e0b", "size": 6}, {"x": 40, "y": 1.5, "label": "onshore wind", "color": "#0891b2", "size": 6}]}
```

Over the last decade solar and wind LCOE fell ~80–90%, which is the real engine
of the energy transition. With the fundamentals in hand, the Intermediate course
designs real systems.

**Next:** test what you've learned.
