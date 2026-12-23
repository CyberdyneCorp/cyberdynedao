# Total stations and electronic data collection

A **total station** combines three instruments in one: an **EDM** for
distance, an **electronic theodolite** for horizontal and vertical
angles, and an on-board **computer** that records and processes readings.
Aim at a **prism** (reflector) on a pole, press measure, and it captures
slope distance, horizontal angle and zenith angle at once - then computes
the point's coordinates on the spot.

The core computation the instrument does for every shot, given the
occupied station coordinates and the reduced observations:

```text
For a sighted point, from station (E0, N0, H0):
  DH = DI * sin(Z)                 horizontal distance
  dE = DH * sin(Az)                easting increment
  dN = DH * cos(Az)                northing increment
  dH = DI * cos(Z) + hi - ht       height increment

  E = E0 + dE
  N = N0 + dN
  H = H0 + dH

  hi = instrument height, ht = target (prism) height
```

Field data is stored in a **collector** and exported (commonly as a
**CSV** of Point, E, N, H, code) into CAD or GIS - no more transcribing
notebooks by hand, which removes a whole class of errors.

A typical exported record:

```text
PT,      E,          N,           H,       CODE
101, 742310.482, 7195402.115, 812.640,  TREE
102, 742318.905, 7195397.220, 812.180,  CURB
103, 742325.117, 7195390.640, 811.905,  CURB
```

**Reflectorless** total stations can measure to a surface without a prism
(useful for facades or hazardous points), and **robotic** ones track the
prism so one person can run the survey alone.

```mermaid
graph TD
    TS["Total station"] --> EDM["EDM distance"]
    TS --> THEO["Electronic theodolite angles"]
    TS --> CPU["Onboard computer"]
    EDM --> COMP["Compute E N H per point"]
    THEO --> COMP
    CPU --> COMP
    COMP --> COLL["Data collector"]
    COLL --> EXP["Export CSV to CAD and GIS"]
```

Remember: the total station turns each aim-and-measure into finished
**coordinates and a code**, recorded digitally - the field-to-office
workflow with the least manual error.
