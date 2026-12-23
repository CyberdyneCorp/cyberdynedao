# Lateral earth pressure (Rankine, Coulomb)

Soil pushes sideways. Any wall that retains a soil mass must resist that
**lateral earth pressure**, and how much pressure depends on whether the
wall can move. Three states matter:

- **At-rest** `K0` - the wall does not move; the soil keeps its in-situ
  horizontal stress. `K0 ~= 1 - sin(phi)` for normally consolidated soil.
- **Active** `Ka` - the wall moves *away* from the soil; the soil relaxes
  and pushes with the minimum pressure. This is the usual design case for
  a free-standing retaining wall.
- **Passive** `Kp` - the wall pushes *into* the soil; the soil resists
  with the maximum pressure. This is the resistance in front of a wall toe
  or an embedded sheet pile.

**Rankine theory** gives the coefficients for a smooth vertical wall with
horizontal backfill:

```text
Rankine coefficients (cohesionless, horizontal backfill):

    Ka = (1 - sin phi) / (1 + sin phi) = tan^2(45 - phi/2)
    Kp = (1 + sin phi) / (1 - sin phi) = tan^2(45 + phi/2)

Active pressure at depth z:   p_a = Ka * gamma * z
Total active thrust on wall height H:
    Pa = 0.5 * Ka * gamma * H^2   (acts at H/3 above the base)

Worked example - dry sand wall, H = 5 m,
gamma = 18 kN/m^3, phi = 32 deg:

    Ka = tan^2(45 - 16) = tan^2(29) = 0.307
    Pa = 0.5 * 0.307 * 18 * 5^2
       = 0.5 * 0.307 * 18 * 25
       = 69.1 kN per metre of wall
    Line of action: 5 / 3 = 1.67 m above the base
```

**Coulomb theory** is more general: it accounts for **wall friction**
(the roughness between wall and soil), a **sloping backfill**, and a
**battered wall face**, by analyzing a sliding soil wedge. Rankine is the
simpler special case; Coulomb is what you use when the geometry or wall
friction cannot be ignored, and it is the basis of most retaining-wall
codes.

Two more effects: **water** behind a wall adds a full hydrostatic pressure
on top of the (reduced, effective-stress) soil pressure, which is why
drainage is critical; and a **surcharge** on the backfill adds a uniform
`Ka * q` to the soil pressure.

```mermaid
graph TD
    WALL["Retaining wall and backfill"] --> MOVE["Does the wall move"]
    MOVE -->|"no movement"| K0["At rest K0"]
    MOVE -->|"away from soil"| KA["Active Ka minimum"]
    MOVE -->|"into the soil"| KP["Passive Kp maximum"]
    KA --> THRUST["Active thrust Pa"]
    THRUST --> POINT["Acts at one third H above base"]
```

Remember: pressure depends on wall movement (active is the design push,
passive the resistance). Rankine handles the simple case; Coulomb adds
wall friction and slope. Always add water and surcharge - and drain the
backfill.
