# Water resources and sanitation overview

Water is the field's oldest and largest domain. Two linked jobs: get
**safe water to people** (supply) and **safely return** what they use
(sanitation). Follow the water through the **urban water cycle**:

1. **Source** - a river, reservoir, or aquifer (groundwater).
2. **Drinking-water treatment** - typically coagulation, flocculation,
   sedimentation, filtration and disinfection, to meet a **potability
   standard** (for example WHO guidelines; in Brazil, the Ministry of
   Health potability rule).
3. **Distribution** - pumped through the network to homes and industry.
4. **Use** - domestic, industrial, agricultural.
5. **Wastewater collection** - sewers carry it away.
6. **Wastewater treatment** - usually preliminary, primary (settling),
   secondary (biological, removing BOD), and sometimes tertiary
   (nutrients, disinfection) before discharge.
7. **Return** - treated effluent goes back to a receiving water body,
   completing the cycle for the next user downstream.

```mermaid
graph LR
    SRC["Source river or aquifer"] --> DWT["Drinking water treatment"]
    DWT --> DIST["Distribution network"]
    DIST --> USE["Homes and industry"]
    USE --> SEW["Sewer collection"]
    SEW --> WWT["Wastewater treatment"]
    WWT --> REC["Receiving water body"]
    REC --> SRC
```

Engineers size these systems from **demand and flow**. A basic water
demand estimate:

```text
Average daily demand
  Q_avg = Population x per_capita_demand
  Example: 50000 people x 150 L/person/day
         = 7,500,000 L/day
         = 7,500 m3/day  (about 86.8 L/s)

Peak flows are a multiple of the average:
  Q_peak = peak_factor x Q_avg   (peak_factor often 1.5 to 2.5)
```

A key sanitation performance number is **treatment efficiency** - the
percent of a pollutant removed:

```text
Removal efficiency
  E = (C_in - C_out) / C_in x 100 percent
  Example (BOD): (200 - 20) / 200 x 100 = 90 percent
```

Remember: supply and sanitation are two halves of one urban water cycle,
sized from population and demand, and judged by whether the water meets a
potability standard going in and a discharge standard coming out.
