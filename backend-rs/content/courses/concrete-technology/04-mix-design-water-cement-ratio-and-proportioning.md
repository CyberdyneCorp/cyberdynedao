# Mix design - water-cement ratio and proportioning

**Mix design** (Portuguese *dosagem*) is choosing the proportions of cement,
water, aggregates and admixtures to hit a target **strength**, **workability**
and **durability** at the lowest sensible cost. The single most important lever
is **Abrams' law**: for workable concrete, compressive strength depends almost
entirely on the **water-cement ratio (w/c)** - the mass of water divided by the
mass of cement. Lower w/c means fewer capillary pores, so higher strength and
lower permeability.

```text
Abrams' law (form):   fc = A / B^(w/c)

  fc  = compressive strength
  w/c = water-cement ratio (by mass)
  A, B = empirical constants for the materials
Lower w/c  ->  higher strength and lower permeability.
```

A practical proportioning path (the logic behind ACI 211 and the ABNT/IPT-ABCP
methods):

1. **Target strength.** Design for f_cm, above the characteristic f_ck, to
   allow for scatter:  `f_cm = f_ck + 1.65 * s`  (s = standard deviation).
2. **Pick w/c** from a strength-vs-w/c curve for your materials, then take the
   *lower* of that and any durability limit (codes cap w/c by exposure class).
3. **Choose water content** from the workability (slump) and max aggregate size.
4. **Compute cement:**  `cement = water / (w/c)`.
5. **Fill with aggregates** (fine + coarse) to close the volume; check the
   minimum cement content the code requires.

Worked example:

```text
Given:  f_ck = 30 MPa,  s = 4 MPa
Target: f_cm = 30 + 1.65 x 4 = 36.6 MPa

Curve gives w/c = 0.50 for 36.6 MPa; durability class caps w/c at 0.55.
Take the lower -> w/c = 0.50.

Slump target needs ~185 kg of water per m3.
Cement = water / (w/c) = 185 / 0.50 = 370 kg/m3   (>= code minimum: OK)
Remaining volume filled with sand + gravel to reach 1 m3.
```

```mermaid
graph TD
    FCK["Target f_ck"] --> FCM["Design f_cm equals f_ck plus 1.65 s"]
    FCM --> WC["Select w/c from strength curve"]
    DUR["Durability exposure limit"] --> WC
    WC --> WATER["Water from slump and aggregate size"]
    WATER --> CEM["Cement from water and w slash c"]
    CEM --> FILL["Fill volume with aggregates"]
    FILL --> CHECK["Check minimum cement and trial batch"]
```

Remember: choose the w/c first (from strength AND durability, take the stricter),
set the water from workability, and cement falls out as water divided by w/c.
Always confirm with a **trial batch** - tables get you close, the real materials
decide.
