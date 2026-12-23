# Climate resilience and adaptation

Decarbonization (**mitigation**) reduces future warming; but the climate is
**already changing**, so infrastructure must also **adapt**. **Resilience**
is the ability of an asset and the system around it to withstand, absorb,
and recover from climate shocks and stresses - floods, heatwaves, drought,
storm surge, and wildfire - over a design life measured in decades.

The engineering shift is from **stationarity** - the old assumption that
the future looks statistically like the past - to designing for a **moving
baseline**. A culvert sized for the historic "1 in 100 year" storm may face
that flow far more often as rainfall intensifies.

A structured adaptation process:

- **Assess exposure and vulnerability** - which hazards, how severe, what
  fails, and who is affected (often the most vulnerable communities).
- **Design for future conditions** - use forward-looking climate
  projections, add freeboard and capacity **headroom**, and choose robust,
  low-regret measures.
- **Prefer green and hybrid infrastructure** - wetlands, permeable
  surfaces, and urban trees provide flood and heat resilience while also
  storing carbon (co-benefits).
- **Build in redundancy and flexibility** - avoid single points of failure;
  design so capacity can be added later.

```mermaid
graph TD
    HAZARD["Climate hazards"] --> ASSESS["Assess exposure and vulnerability"]
    ASSESS --> DESIGN["Design for future conditions"]
    DESIGN --> GREEN["Green and hybrid infrastructure"]
    DESIGN --> REDUND["Redundancy and headroom"]
    GREEN --> RESILIENT["Resilient system"]
    REDUND --> RESILIENT
    RESILIENT --> RECOVER["Withstand and recover"]
```

A worked **climate-adjusted design flow** for a stormwater culvert:

```text
Rational method:  Q = C x i x A / 360   (Q in m3/s, i in mm/h, A in ha)

Historic design storm:
  C = 0.70   i = 60 mm/h   A = 25 ha
  Q_hist = 0.70 x 60 x 25 / 360 = 2.92 m3/s

Climate uplift: projections add +20% to design rainfall intensity
  i_future = 60 x 1.20 = 72 mm/h
  Q_future = 0.70 x 72 x 25 / 360 = 3.50 m3/s

The culvert must pass 3.50 m3/s, not 2.92 m3/s - about 20% more capacity.
Sizing to the historic flow would under-design it for its service life.
```

Remember: mitigation limits how bad it gets; adaptation prepares for what is
already coming. Design for a moving baseline, add headroom, and use nature
where it pays double.
