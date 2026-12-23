# Collection and transport

**Collection** is the most visible - and usually the most expensive - part
of the system, often 50 to 70 percent of total cost. The engineering task
is to move a known daily mass of waste from thousands of generation points
to a treatment or disposal site with the fewest trucks, kilometres and
hours.

The core decisions:

- **Collection frequency** - how often each route is served (daily for
  dense organic-rich areas, less for recyclables).
- **Vehicle type** - **compactor trucks** (a compaction ratio of about 3:1
  raises payload density from ~200 to ~600 kg per cubic metre), skip
  loaders, or side-loaders.
- **Route design** - minimise deadheading (driving without collecting);
  heuristics turn streets into an efficient path, an "arc routing" problem.
- **Transfer stations** - when the disposal site is far, small collection
  trucks tip into large transfer trailers so the long haul moves more mass
  per trip, cutting cost and emissions.

Sizing a fleet is a mass-and-time balance. You need the daily mass, the
effective truck payload, and how many trips a truck can make in a shift:

```text
Fleet sizing (worked example)
  Daily waste to collect:        270 t/day
  Compactor effective payload:   10 t per trip
  Trips per truck per shift:     3
  Truck capacity per day = 10 t x 3 = 30 t/day

  Trucks needed = daily waste / capacity per truck
                = 270 / 30 = 9 trucks
  Add ~15 percent spare for maintenance -> round up to 11 trucks
```

```mermaid
graph LR
    GEN["Generation points"] --> COLLECT["Compactor collection route"]
    COLLECT --> TS["Transfer station"]
    TS --> HAUL["Long haul trailer"]
    HAUL --> DEST["Treatment or landfill"]
    COLLECT -->|"short haul"| DEST
```

Remember: collection is where most of the money goes, so small gains in
route efficiency, compaction and transfer logistics dominate the economics
of the whole system.
