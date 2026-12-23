# Flood modeling and stormwater management plans

Sizing single pipes with the Rational Method is fine for small catchments, but
a whole city needs a **model** and a **plan**. Flood modeling links rainfall to
water levels so engineers can see *where* and *how deep* flooding will be, and
test fixes before building them.

A flood model has two coupled parts:

- **Hydrology** - turn a design storm into flow over time (a **hydrograph**),
  accounting for infiltration losses and catchment response.
- **Hydraulics** - route those flows through pipes, channels, and floodplains
  (1D in the network, often **2D** across the terrain surface) to get water
  depth and extent. Tools such as **SWMM** (EPA Storm Water Management Model),
  HEC-RAS, and MIKE do this.

A key idea a model captures that a simple pipe calc misses: **detention**. A
storage basin cannot reduce the total volume of rain, but by holding the peak
and releasing it slowly it **cuts the peak flow** downstream - flattening the
hydrograph so the receiving channel is not overwhelmed.

The engineering wraps into a **Stormwater / Drainage Master Plan** (in Brazil
a Plano Diretor de Drenagem), which sets design return periods, maps flood
risk, protects floodplains and drainage easements, and often mandates
**on-site detention** so new development does not increase the peak leaving
its lot.

```mermaid
graph TD
    STORM["Design storm IDF"] --> HYDRO["Hydrology model hydrograph"]
    HYDRO --> ROUTE["Hydraulic routing 1D and 2D"]
    ROUTE --> MAP["Flood depth and extent map"]
    MAP --> PLAN["Drainage master plan"]
    PLAN --> DET["Detention basins and on-site storage"]
    DET --> HYDRO
```

**Worked example - detention basin volume (simple mass balance).** A
development's design storm produces an inflow peak of Q.in = 4.0 m3/s over an
effective duration of 30 min. The downstream channel can safely accept only
Q.out = 1.5 m3/s. Estimate the storage a detention basin must provide.

```text
Approximate required storage = (excess inflow) * duration:

  Q.excess = Q.in - Q.out = 4.0 - 1.5 = 2.5 m3/s
  duration = 30 min = 1800 s

  V.storage ~= Q.excess * duration
            = 2.5 * 1800
            = 4500 m3

So a basin of roughly 4500 m3 (e.g. 1.5 m deep over ~3000 m2) holds the peak
and releases it at the safe 1.5 m3/s rate. (A full design routes the inflow
hydrograph through the basin's stage-storage-discharge curve; this mass
balance is the first-cut estimate.)
```

Remember: model the storm as a hydrograph, route it to get flood depth, and
use **detention** plus a master plan to cap the peak - so the city grows
without pushing its floods onto everyone downstream.
