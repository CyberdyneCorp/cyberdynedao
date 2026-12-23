# Floods and flood risk

A **flood** is water covering land that is normally dry. The common types
are **riverine** (a river overtops its banks after heavy or prolonged
rain), **flash** (intense rain on steep or urban catchments, minutes to
hours), and **coastal** (storm surge and high tides). Urbanisation makes
all of them worse: paving replaces soil, so rain that once soaked in now
runs off fast.

Flood hazard is described statistically by the **return period** - the
average interval between floods of a given size. Its inverse is the
annual exceedance probability:

```text
Return period and exceedance probability
  T  = return period in years
  P  = annual exceedance probability = 1 / T
  A "100-year flood" has T=100, so P = 0.01 (1 percent chance each year)

Rational method for a design peak flow (small catchments):
  Q = C x i x A / 360      (Q in m3/s, i in mm/h, A in hectares)
  C = runoff coefficient (0.10 grass ... 0.95 asphalt)

  Example:  C = 0.80 (urban), i = 60 mm/h, A = 50 ha
  Q = 0.80 x 60 x 50 / 360 = 6.7 m3/s
```

The runoff coefficient C is why cities flood: raising C from 0.3 to 0.8
more than doubles the peak flow for the same rain.

Management combines **structural** measures (levees, detention basins,
restored floodplains that store water) and **non-structural** ones
(flood-hazard maps, zoning that keeps building out of the floodway, and
warning systems). Tools like **HEC-RAS** and **SWMM** simulate how a flood
wave spreads so engineers can size defences and draw hazard maps.

```mermaid
graph TD
    RAIN["Heavy or prolonged rain"] --> RUNOFF["Fast urban runoff"]
    RUNOFF --> RISE["River or drainage rises"]
    RISE --> MAP["Flood hazard mapping"]
    MAP --> STRUCT["Levees and detention basins"]
    MAP --> NONSTRUCT["Zoning and warnings"]
    STRUCT --> RISK["Reduced flood risk"]
    NONSTRUCT --> RISK
```

Remember: a "100-year flood" is a probability, not a schedule - two can
strike in consecutive years. Design to a return period, but plan for the
flood that exceeds it.
