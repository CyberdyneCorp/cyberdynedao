# Urban micro- and macro-drainage

**Urban drainage** is the third sanitation service: managing the **rain** that
falls on a city. Unlike sewage, stormwater is clean-ish but arrives in huge,
sudden volumes, and urbanization makes it worse - roofs and pavement are
**impervious**, so water that once soaked in now runs off fast.

Drainage is split by scale:

- **Microdrainage** - the local, in-street system: roof and lot drainage,
  street gutters, **inlets** (bocas de lobo), the buried storm sewer pipes,
  and manholes. Sized for frequent storms (return period **T** around 2 to 10
  years).
- **Macrodrainage** - the receiving system for whole catchments: main
  channels, natural and canalized **streams and rivers**, detention/retention
  basins, and large culverts. Sized for rarer, larger storms (T of 25, 50, or
  100 years).

The workhorse for small urban catchments is the **Rational Method**, which
turns a design rainfall intensity into a peak runoff flow:

```text
Rational Method:   Q = C * i * A / 3.6    (SI, Q in m3/s)

where
  Q = peak runoff flow (m3/s)
  C = runoff coefficient (0 to 1): fraction of rain that runs off
      (asphalt ~0.90, roofs ~0.85, lawns ~0.15)
  i = rainfall intensity (mm/h) for the design return period and a
      duration equal to the catchment's time of concentration tc
  A = drainage area (km2)
  3.6 = unit-conversion constant
```

The **time of concentration tc** is how long water takes to travel from the
farthest point of the catchment to the outlet; you read **i** off an **IDF**
(intensity-duration-frequency) curve for that tc and the chosen return period.

```mermaid
graph TD
    RAIN["Design rainfall on catchment"] --> ROOF["Roofs and lots"]
    RAIN --> STREET["Streets and gutters"]
    ROOF --> INLET["Inlets bocas de lobo"]
    STREET --> INLET
    INLET --> MICRO["Microdrainage storm sewers"]
    MICRO --> MACRO["Macrodrainage channels and rivers"]
    MACRO --> DET["Detention basin then outfall"]
```

**Worked example - peak runoff by the Rational Method.** A 0.25 km2 catchment
is 70% paved (C = 0.90) and 30% green (C = 0.20). For the design storm,
i = 90 mm/h.

```text
Weighted runoff coefficient:
  C = 0.70 * 0.90 + 0.30 * 0.20
    = 0.63 + 0.06
    = 0.69

Peak flow:
  Q = C * i * A / 3.6
    = 0.69 * 90 * 0.25 / 3.6
    = 15.525 / 3.6
    = 4.31 m3/s
```

Remember: microdrainage handles the frequent street-level storm, macrodrainage
the rare catchment-scale flood, and the Rational Method (Q = C i A / 3.6) links
a design rainfall to the peak flow you must convey.
