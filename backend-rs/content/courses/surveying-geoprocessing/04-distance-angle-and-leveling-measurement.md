# Distance, angle and leveling measurement

Every survey is built from three basic observations: **distances**,
**angles**, and **height differences**.

**Distances.** Modern instruments measure distance electronically (EDM -
electronic distance measurement) by timing an infrared or laser signal to
a prism or surface. A distance measured along the slope must be reduced to
the **horizontal distance** used on plans:

```text
Horizontal distance from slope distance and zenith angle:
  DH = DI * sin(Z)

  DI = slope (inclined) distance
  Z  = zenith angle (measured from vertical)

Example: DI = 152.480 m, Z = 87 deg 30'
  sin(87.5 deg) = 0.99905
  DH = 152.480 * 0.99905 = 152.335 m
```

**Angles.** Two kinds matter. A **horizontal angle** is the angle between
two directions measured in the horizontal plane; a **vertical (zenith)
angle** is measured from the vertical. Directions are given as a
**bearing** or **azimuth** (azimuth = angle clockwise from North, 0 to
360 degrees).

**Leveling.** A height difference between two points is found by reading a
graduated staff through a level. The **backsight (BS)** is the reading on
the known point; the **foresight (FS)** is on the new point:

```text
Height difference and new elevation:
  dH = BS - FS
  H_new = H_known + (BS - FS)

Example: H_known = 100.000 m, BS = 1.235 m, FS = 1.867 m
  dH = 1.235 - 1.867 = -0.632 m
  H_new = 100.000 - 0.632 = 99.368 m
```

```mermaid
graph LR
    INS["Field observation"] --> D["Distance by EDM"]
    INS --> A["Angle horizontal and zenith"]
    INS --> L["Level reading staff"]
    D --> DH["Horizontal distance"]
    A --> AZ["Azimuth or bearing"]
    L --> HD["Height difference"]
    DH --> POS["Point position"]
    AZ --> POS
    HD --> POS
```

Remember: raw field readings are along the slope and relative to the
instrument - you always **reduce** them (to horizontal, to azimuth, to a
datum) before they become coordinates.
