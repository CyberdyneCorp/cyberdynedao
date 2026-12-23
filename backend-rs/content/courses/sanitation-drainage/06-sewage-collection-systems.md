# Sewage collection systems

Where the supply network is **pressurized and branching outward**, a
**sanitary sewer** system is the mirror image: it runs by **gravity**,
converging inward, collecting used water from every building and carrying it
to the treatment plant.

Key components:

- **House connections** feed into **collector sewers** running under the
  streets.
- Collectors join **trunk sewers** (interceptors) that gather large areas.
- **Manholes** (pocos de visita) sit at every junction, change of direction,
  slope, or diameter, for inspection and cleaning.
- Where gravity cannot continue (a low point), a **lift/pumping station**
  raises the flow to resume gravity flow downstream.

Two design principles dominate. First, the **separate system**: Brazilian
practice (and most modern codes) keeps **sanitary sewage** and **stormwater**
in entirely different pipe networks, so the treatment plant is not flooded by
rain. Second, **partially full gravity flow**: sewers are sized to run
part-full (commonly a maximum depth y/D around 0.75) so a ventilated air space
remains above the flow and carries off gases.

Two hydraulic limits govern the slope:

- A **minimum self-cleansing velocity** (about 0.6 m/s at least once a day, or
  a minimum tractive force near 1.0 Pa) to keep solids moving and avoid
  deposits.
- A **maximum velocity** (about 5 m/s) to limit erosion of the pipe.

```mermaid
graph TD
    H1["House connection"] --> COL["Collector sewer"]
    H2["House connection"] --> COL
    COL --> MH["Manhole junction"]
    MH --> TRUNK["Trunk interceptor"]
    TRUNK --> LIFT["Lift station if needed"]
    LIFT --> ETE["Treatment plant"]
```

**Worked example - self-cleansing slope.** A collector must carry a peak
Q = 20 L/s = 0.020 m3/s in a D = 0.20 m pipe flowing at y/D = 0.75. Manning's
equation gives the required slope:

```text
Manning:  Q = (1/n) * A * R^(2/3) * S^(1/2)   ->   S = ( Q*n / (A * R^(2/3)) )^2

At y/D = 0.75 for D = 0.20 m (circular pipe geometry):
  A (flow area)          = 0.0247 m2
  R (hydraulic radius)   = 0.0608 m
  n (PVC roughness)      = 0.013

  A * R^(2/3) = 0.0247 * 0.0608^(2/3) = 0.0247 * 0.1543 = 0.003811

  S = ( 0.020 * 0.013 / 0.003811 )^2
    = ( 0.0682 )^2
    = 0.00465  ->  about 0.47%, i.e. ~4.7 m drop per km.

Velocity check: v = Q / A = 0.020 / 0.0247 = 0.81 m/s  (> 0.6 m/s, self-cleansing OK)
```

Remember: sanitary sewers are gravity systems designed part-full, on a slope
tuned to stay above the self-cleansing velocity but below the erosion limit -
kept strictly separate from stormwater.
