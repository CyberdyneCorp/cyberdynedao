# Material characterization tests

Specifications are only meaningful if you can **measure** whether a
material meets them. Characterization tests are the shared laboratory
toolkit that turns "this looks strong" into a number with a standard
behind it. They fall into a few families.

**Mechanical tests** - how the material responds to load:

- **Compressive strength** - the defining test for concrete, mortar and
  masonry. Concrete is cast into standard **cylinders** (150 x 300 mm,
  NBR 5739 / ASTM C39) or cubes, cured, and crushed at **28 days**.
- **Tensile test** - pull a specimen to rupture; gives yield, ultimate
  strength and elongation for steel.
- **Flexural (bending) test** - a beam under load; used for concrete
  modulus of rupture and for timber.
- **Hardness / abrasion** - resistance to surface wear.

**Physical tests** - describe the material without breaking it by load:

- **Density and specific gravity**, **water absorption and voids**,
  **moisture content**, and **granulometry (sieve analysis)**.

**Non-destructive tests (NDT)** - assess a material in place without
damaging it: the **rebound hammer (esclerometro)** estimates surface
concrete strength, **ultrasonic pulse velocity** finds voids and cracks,
and **rebar locators** map reinforcement.

The headline example - **concrete compressive strength**:

```text
Concrete cylinder compressive strength (NBR 5739 / ASTM C39)
------------------------------------------------------------
fc = P / A          P = failure load, A = cross-section area

Standard cylinder: 150 mm diameter, 300 mm high, tested at 28 days
  area A = pi/4 * (150 mm)^2 = 17,671 mm^2
  failure load P = 530,000 N
  fc = 530,000 / 17,671 = 30.0 MPa   ->  a C30 concrete

Acceptance uses the characteristic strength fck (the 5% fractile),
estimated from the test batch:  fck ~ fcm - 1.65 * s   (s = std dev)
```

```mermaid
graph TD
    SPEC["Material specimen"] --> MECH["Mechanical tests"]
    SPEC --> PHYS["Physical tests"]
    SPEC --> NDT["Non destructive tests"]
    MECH --> COMP["Compression cylinders"]
    MECH --> TENS["Tension steel bars"]
    PHYS --> ABS["Absorption and density"]
    NDT --> HAMMER["Rebound hammer in place"]
    COMP --> FC["Characteristic strength fck"]
```

Remember: every spec value points to a **standard test**. Concrete is
judged by **28-day compressive strength on standard cylinders**, and
acceptance is based on the **characteristic strength (fck)**, not a single
lucky specimen.
