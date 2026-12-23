# Distributed generation & microgrids

**Distributed generation (DG)** means many small sources connected near the load —
rooftop solar, small wind, fuel cells, diesel/gas gensets, batteries. It cuts
transmission loss and adds resilience, but it also reverses power flow on feeders
designed for one-way flow, complicating voltage regulation and protection.

A **microgrid** groups local generation, storage and loads behind a single point
of common coupling, with a controller that can run **grid-connected** *or*
disconnect and run **islanded**:

- **Grid-connected** — the main grid sets voltage and frequency; the microgrid
  imports/exports as needed.
- **Islanded** — when the grid fails, the microgrid **seamlessly disconnects** and
  its own sources hold voltage and frequency (a battery inverter usually
  "forms the grid").

The hard part is the transition (intentional islanding and resynchronisation) and
keeping frequency stable with little inertia. Microgrids power campuses,
hospitals and remote communities, and during a wider outage they "**island**" to
keep critical loads alive.

The duck-curve effect of midday solar on a feeder — net demand the grid must
serve dips at noon and ramps hard in the evening:

```plot
{"title": "Net load with rooftop solar: the midday 'duck' dip", "xLabel": "hour of day", "yLabel": "net demand (GW)", "xRange": [0, 24], "yRange": [0, 12], "grid": true, "functions": [{"expr": "6 + 3*exp(-(x-8)^2/4) + 4*exp(-(x-19)^2/6)", "label": "gross demand", "color": "#94a3b8"}, {"expr": "6 + 3*exp(-(x-8)^2/4) + 4*exp(-(x-19)^2/6) - 5*exp(-(x-13)^2/8)", "label": "net of solar", "color": "#2563eb"}]}
```

**Next:** the storage that fills those dips and ramps.
