# Hybrid systems & microgrids: sizing & dispatch

A **microgrid** is a local cluster of generation, storage and loads that can run
**grid-connected** or **islanded**. A **hybrid system** combines complementary
sources — e.g. solar + wind + battery + a backup generator — so their weaknesses
cancel.

**Sizing** is an optimisation: pick PV, wind and battery capacities to meet load
at minimum lifetime cost (LCOE from the Basics course) subject to a reliability
target — the **loss-of-load probability**, how often you are allowed to fall
short. Oversize and you waste capital on curtailed energy; undersize and you run
the diesel backup too often.

**Dispatch** is the minute-to-minute control: given current generation, load and
SoC, decide what charges, discharges or curtails. A simple **rule-based**
strategy:

1. Serve load directly from renewables first.
2. **Surplus** → charge the battery (then curtail if full).
3. **Deficit** → discharge the battery; if empty, start the backup generator.

```plot
{"title": "Microgrid dispatch: solar vs load over a day (battery fills the gap)", "xLabel": "hour of day", "yLabel": "power (kW)", "xRange": [0, 24], "yRange": [0, 12], "functions": [{"expr": "9*exp(-((x-13)^2)/14)", "label": "solar generation", "color": "#f59e0b"}, {"expr": "5 + 2*sin((x-8)/24*2*pi)", "label": "load demand", "color": "#2563eb"}]}
```

Where the orange solar curve sits **above** the blue load, the surplus charges
the battery; where it sits **below** (mornings, evenings), the battery covers the
gap. Smarter dispatch uses forecasts and optimisation (e.g. model-predictive
control) to plan the battery's day ahead. **EVs are mobile batteries** in this
picture — which is the next lesson.

**Next:** turning parked EVs into grid assets.
