# The cellular concept

Spectrum is scarce, so we cannot give every user their own frequency. The
**cellular** idea splits the coverage area into **cells**, each served by a base
station, and **reuses** the same frequencies in cells far enough apart that they
do not interfere. A group of cells using all the channels once is a **cluster**
of size $N$ (typical $N = 3, 4, 7$); the spectrum is reused every cluster.

```mermaid
flowchart TB
  subgraph Cluster["frequency-reuse cluster (N = 7)"]
    C1["cell f1"]
    C2["cell f2"]
    C3["cell f3"]
    C4["cell f4"]
    C5["cell f5"]
    C6["cell f6"]
    C7["cell f7"]
  end
  Cluster --> R1["repeat cluster: f1 reused here"]
  Cluster --> R2["repeat cluster: f1 reused here"]
```

Smaller cells → more reuse → more total capacity, which is why dense cities use
tiny cells (microcells, femtocells). Halving the cell radius roughly *quadruples*
the number of cells in an area, so total capacity climbs steeply as cells shrink:

```plot
{"title": "Smaller cells → many more cells per area → more capacity", "xLabel": "cell radius (relative)", "yLabel": "cells per unit area (∝ capacity)", "xRange": [0.4, 4], "yRange": [0, 7], "functions": [{"expr": "1/x^2", "label": "cells per area ∝ 1/radius²", "color": "#2563eb"}], "points": [{"x": 1, "y": 1, "label": "baseline cell", "color": "#dc2626", "size": 6}, {"x": 0.5, "y": 4, "label": "half radius → 4× cells", "color": "#16a34a", "size": 6}]}
```

The cost is **co-channel interference** from distant cells reusing your
frequency, controlled by the **reuse distance**.

As a user moves out of one cell and into another, the network performs a
**handover** (handoff): it transfers the active call to the new base station
before the old link dies.

```mermaid
flowchart LR
  MS["mobile moving →"] --> BS1["base station A (signal weakening)"]
  MS --> BS2["base station B (signal rising)"]
  BS1 --> MSC["mobile switching centre: trigger handover"]
  BS2 --> MSC
  MSC --> H["call seamlessly moved A → B"]
```

Cells, reuse and handover together are what make a *mobile* network mobile.

**Next:** the budget that decides whether the link closes at all.
