# Rainfall-runoff modeling (rational method, SCS)

To size a culvert or a storm sewer you need a **design discharge** from a
**design rainfall**. Two workhorse methods dominate practice: the
**rational method** (small, urban catchments) and the **SCS/NRCS curve
number method** (larger and rural catchments).

**The rational method** gives a peak flow directly:

```text
Rational method:  Q = C * i * A     (SI:  Q = C i A / 3.6)

  Q = peak discharge (m3/s)
  C = runoff coefficient (dimensionless, 0 to 1)
  i = rainfall intensity (mm/hr) for a duration = time of concentration
  A = catchment area (km2)
  3.6 = unit-conversion factor for these units

Example: a 0.4 km2 parking-lot catchment, C = 0.85 (mostly paved),
design intensity i = 90 mm/hr:
  Q = (0.85 * 90 * 0.4) / 3.6 = 8.5 m3/s
```

The key assumptions: rainfall is uniform, the storm lasts at least the
**time of concentration** (so the whole basin contributes at once), and C
is constant. That is why it is trusted only on **small** basins, commonly
under about 80 hectares.

**The SCS curve number method** estimates the **runoff depth** from total
rainfall using a single parameter, the **curve number (CN)**, which
encodes soil type and land use (CN near 100 is paved and impervious;
lower CN is porous and vegetated):

```text
SCS runoff:
  S = (25400 / CN) - 254       (potential retention, mm)
  Q = (P - 0.2 S)^2 / (P + 0.8 S)   for  P > 0.2 S,  else Q = 0

  0.2 S is the initial abstraction (interception plus early infiltration)

Example: P = 75 mm design rainfall, CN = 80:
  S = 25400/80 - 254 = 317.5 - 254 = 63.5 mm
  0.2 S = 12.7 mm, and P = 75 > 12.7, so runoff occurs
  Q = (75 - 12.7)^2 / (75 + 0.8*63.5)
    = (62.3)^2 / (75 + 50.8)
    = 3881 / 125.8  =  30.9 mm of runoff
```

```mermaid
graph TD
    START["Design storm rainfall"] --> SIZE{"Small urban catchment"}
    SIZE -->|"yes"| RAT["Rational method Q equals CiA"]
    SIZE -->|"no"| SCS["SCS curve number method"]
    RAT --> PEAK["Peak discharge"]
    SCS --> DEPTH["Runoff depth"]
    DEPTH --> HYDRO["Convert to hydrograph and peak"]
    PEAK --> DESIGN["Size the structure"]
    HYDRO --> DESIGN
```

Choosing between them: the rational method gives a **peak** fast for a
small paved area; the SCS method gives a **volume and hydrograph** and
scales to larger, mixed-land-use basins. Both turn a design rainfall into
the design flow that structures must carry.

Remember: pick the method to match the basin. Small and paved - rational.
Larger and mixed - curve number. Either way, the design rainfall in
drives the design discharge out.
