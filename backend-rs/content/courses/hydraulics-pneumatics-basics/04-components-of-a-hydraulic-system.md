
# Components of a hydraulic system

Every hydraulic system is the same handful of building blocks arranged around an
**energy chain**: an electric motor drives a **pump** that converts mechanical
power to fluid power; **valves** direct and regulate the flow; an **actuator**
(cylinder or motor) converts it back to mechanical work; the fluid returns to a
**reservoir** through a **filter** and **cooler**.

- **Power unit**: prime mover + pump + reservoir + filter.
- **Control**: directional, pressure and flow valves.
- **Actuator**: linear cylinder or rotary motor.
- **Conditioning**: filters, coolers, accumulators.
- **Safety**: the **relief valve** caps system pressure (a must — fluid is nearly
  incompressible, so a dead-headed pump would otherwise spike to failure).

The reservoir does more than store oil: it de-aerates, settles contaminants and
dissipates heat. Cleanliness (ISO 4406 code) is the single biggest driver of
component life.

```mermaid
flowchart LR
  M["Electric motor"] --> P["Pump"]
  T["Reservoir + filter"] --> P
  P --> RV["Relief valve (safety)"]
  P --> DV["Directional valve"]
  DV --> A["Cylinder / motor"]
  A --> T
```

```plot
{"title": "System pressure capped by the relief valve", "xLabel": "load demand (relative)", "yLabel": "system pressure (bar)", "xRange": [0, 10], "yRange": [0, 250], "grid": true, "functions": [{"expr": "25*x", "label": "rising with load", "color": "#2563eb"}, {"expr": "200", "label": "relief setting", "color": "#dc2626"}]}
```

**Next:** compressed air — how pneumatics differs from hydraulics.
