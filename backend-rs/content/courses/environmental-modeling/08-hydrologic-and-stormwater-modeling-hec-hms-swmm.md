# Hydrologic and stormwater modeling (HEC-HMS, SWMM)

**Hydrologic models** convert rainfall into runoff and route it through a
watershed to predict streamflow - the basis for flood forecasting and
drainage design. The core problem is **rainfall-runoff transformation**:
not all rain becomes runoff; some infiltrates, some is intercepted or
evaporates. The remainder is **effective precipitation**.

A widely used method is the **SCS Curve Number**, which lumps land use and
soil type into a single **curve number (CN)**:

```text
SCS-CN runoff:
  S = (25400 / CN) - 254        (mm, potential retention)
  Q = (P - 0.2*S)^2 / (P + 0.8*S)   for P > 0.2*S, else Q = 0

  P  = rainfall depth (mm)
  Q  = runoff depth (mm)
  CN = 30 (permeable) to 98 (paved), from soil group and land cover

Example: P = 75 mm, CN = 85
  S = 25400/85 - 254 = 44.8 mm
  Q = (75 - 0.2*44.8)^2 / (75 + 0.8*44.8) = (66.0)^2 / 110.8 = 39.3 mm
```

**HEC-HMS** (US Army Corps of Engineers) assembles these pieces - loss
method, a **unit hydrograph** to shape the runoff into a flow-versus-time
curve, and channel **routing** - into a basin model that produces the
**design flood hydrograph**. It is the standard for watershed hydrology and
flood studies.

For the **urban** side, **SWMM** (EPA Storm Water Management Model) simulates
runoff over subcatchments and then routes it through a network of pipes,
channels, storage and pumps - solving the hydraulics of the drainage system,
including surcharge and flooding. SWMM also models green infrastructure
(bioretention, permeable pavement) as Low Impact Development controls.

```mermaid
graph LR
    RAIN["Rainfall hyetograph"] --> LOSS["Losses infiltration"]
    LOSS --> EFF["Effective rainfall"]
    EFF --> UH["Unit hydrograph transform"]
    UH --> HYD["Runoff hydrograph"]
    HYD --> ROUTE["Route through channels or pipes"]
    ROUTE --> PEAK["Design peak flow"]
```

Remember: hydrology is rainfall minus losses, transformed to a hydrograph
and routed to a peak. HEC-HMS does the watershed and flood side; SWMM does
the urban drainage network and green infrastructure.
