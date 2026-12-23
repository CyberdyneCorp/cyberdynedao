# Highway planning and traffic studies

Before a single line is drawn, you must answer: **how many vehicles, of
what type, will use this road, now and in the design year?** Everything
downstream - number of lanes, pavement thickness, geometry - depends on
that forecast.

The core measured quantity is **AADT** (Annual Average Daily Traffic): the
total yearly traffic divided by 365. But design is not driven by an
average; it is driven by a busy-but-not-extreme hour. The standard is the
**Design Hourly Volume (DHV)**, taken as the **30th highest hourly volume**
of the year - high enough to matter, not so rare it is uneconomic to
serve.

Key relationships:

- **DHV = AADT x K** - the K factor (often 0.08 to 0.12 on rural roads)
  converts daily to the design hour.
- **DDHV = DHV x D** - the directional split D (often around 0.60) gives
  the peak-direction volume that sizes the lanes.
- Traffic is **grown** to the design year with a compound rate:
  future volume = present volume x (1 + i) ^ n.

A worked forecast:

```text
Given:  AADT = 12,000 veh/day
        annual growth i = 3%, design period n = 20 years
        K = 0.10   D = 0.60

Design-year AADT = 12,000 x (1 + 0.03)^20
                 = 12,000 x 1.806
                 = 21,673 veh/day

DHV  = 21,673 x 0.10          = 2,167 veh/h  (both directions)
DDHV = 2,167  x 0.60          = 1,300 veh/h  (peak direction)

-> the peak-direction design volume is ~1,300 veh/h,
   which then drives the lane count via capacity analysis.
```

Traffic studies also classify vehicles (cars vs trucks matter enormously
for pavement) and count turning movements at intersections. The truck
share feeds directly into the pavement load calculation you will meet in
the flexible-pavement lesson.

```mermaid
graph LR
    COUNT["Traffic counts and AADT"] --> GROW["Grow to design year"]
    GROW --> DHV["Design hourly volume"]
    DHV --> DDHV["Peak direction DDHV"]
    DDHV --> LANES["Lane count and geometry"]
    COUNT --> CLASS["Vehicle classification"]
    CLASS --> LOADS["Truck loads for pavement"]
```

Remember: the design volume is a chosen busy hour in a forecast year, not
today's average - plan for the road you will need, not the one you have.
