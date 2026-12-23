# Precipitation and rainfall analysis

**Precipitation** is the input that everything downstream depends on, so
measuring and summarizing it well is the first job in any study. Rain is
recorded at point **gauges** (tipping-bucket or weighing), and increasingly
estimated over areas by **weather radar** and **satellite**. A single
gauge measures one point; a watershed needs an **areal average**.

Three classic methods convert point gauges into a basin-average rainfall:

- **Arithmetic mean** - just average the gauges. Fine when gauges are
  evenly spread and terrain is flat.
- **Thiessen polygons** - weight each gauge by the area closest to it
  (its polygon). Handles uneven gauge spacing.
- **Isohyetal method** - draw contours of equal rainfall (isohyets) and
  weight by the area between them. Best where orography matters, but
  needs judgment.

```mermaid
graph TD
    GAUGES["Point rain gauges"] --> ARITH["Arithmetic mean"]
    GAUGES --> THIESSEN["Thiessen polygons"]
    GAUGES --> ISO["Isohyetal contours"]
    ARITH --> AREAL["Areal average rainfall"]
    THIESSEN --> AREAL
    ISO --> AREAL
    AREAL --> DESIGN["Input to runoff design"]
```

**Worked example - Thiessen areal average.** Three gauges cover a basin.
Each gauge has a rainfall depth and a Thiessen polygon area:

```text
Gauge   Rain P (mm)   Polygon area A (km2)   P * A
  A         62              18               1116
  B         48              25               1200
  C         75              12                900
-------------------------------------------------
 Sum                        55               3216

Thiessen average = sum(P*A) / sum(A)
                 = 3216 / 55  =  58.5 mm

A plain arithmetic mean would give (62 + 48 + 75) / 3 = 61.7 mm.
Thiessen is lower here because gauge B (the driest) covers the
largest area - area weighting matters.
```

A second everyday task is checking a gauge record for consistency. A
**double-mass curve** plots a station's cumulative rainfall against the
cumulative average of nearby stations; a change in slope flags when a
gauge was moved or its exposure changed, and the record is corrected by
the slope ratio.

Remember: garbage in, garbage out. Get the rainfall input right -
correctly averaged over the basin and checked for consistency - before
trusting any runoff or flood number that follows.
