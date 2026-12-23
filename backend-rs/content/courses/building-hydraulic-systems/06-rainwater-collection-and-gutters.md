# Rainwater collection and gutters

**Rainwater (stormwater)** drainage carries rain off roofs and paved areas
quickly, kept separate from sewage. In Brazil it follows **NBR 10844**.
The chain: roof surface -> **gutter (calha)** -> **downpipe
(condutor vertical)** -> horizontal drain -> soakaway, detention tank, or
storm sewer.

Sizing starts from a **design rainfall intensity** - a rare, intense storm
the system must handle without overflowing, expressed in mm/h and chosen
from **IDF (intensity-duration-frequency)** curves for the city and a
return period (often 5 min duration, 5 to 25 year return).

The core relation is the **Rational Method**:

```text
Q = C x i x A / 3600   (SI, with Q in L/s)

  Q = design flow (L/s)
  C = runoff coefficient (roofs ~ 1.0; asphalt ~ 0.9; lawn ~ 0.2)
  i = rainfall intensity (mm/h)
  A = catchment area (m2)
```

```mermaid
graph TD
    ROOF["Roof surface"] --> GUT["Gutter"]
    GUT --> DOWN["Downpipe"]
    DOWN --> HORIZ["Horizontal drain"]
    HORIZ --> DET["Detention tank"]
    DET --> STORM["Storm sewer or soakaway"]
```

**Worked example - flow from a roof and downpipe count.**

```text
Roof area A = 200 m2
Design intensity i = 150 mm/h  (from the local IDF curve)
Runoff coefficient C = 1.0  (impervious roof)

Q = C x i x A / 3600
Q = 1.0 x 150 x 200 / 3600
Q = 30000 / 3600 = 8.33 L/s

A 75 mm downpipe carries roughly 4 to 5 L/s (NBR 10844 tables, depending
on gutter head). 8.33 / 4.5 = 1.85, so use 2 downpipes of 75 mm (or one
100 mm pipe). Gutters get a slope of about 0.5 percent toward the outlets.
```

Remember: stormwater is a **peak-flow** problem - size for the rare
intense storm, keep it separate from sewage, and give every roof enough
downpipe capacity so it never backs up and floods.
