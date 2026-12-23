# Retaining walls (gravity, cantilever, anchored)

A **retaining wall** holds a soil mass at a slope steeper than it could
stand on its own. The earth pressure from the previous lesson is the load;
the wall must be checked against several failure modes at once.

The main types, by how they resist the thrust:

- **Gravity wall** - a massive block of concrete or masonry whose sheer
  weight resists sliding and overturning. Simple, used for lower heights.
- **Cantilever wall** - a slender reinforced-concrete stem on a base slab.
  The weight of backfill sitting on the **heel** helps hold it down, so it
  uses far less material than a gravity wall - the workhorse up to ~8 m.
- **Counterfort wall** - a cantilever with triangular ribs tying stem to
  base, for greater heights.
- **Anchored / tied-back wall** - a sheet-pile or diaphragm wall held by
  **ground anchors** (tendons grouted into stable soil behind the failure
  wedge). Used for deep excavations where a free-standing wall is
  impractical.

Every retaining wall is checked against three **external** failures plus
internal structural strength:

```text
Retaining-wall stability checks (per metre of wall):

  1. Overturning about the toe:
       FS_ot = (sum resisting moments) / (overturning moment) >= 2.0
  2. Sliding along the base:
       FS_sl = (friction + passive) / (horizontal thrust) >= 1.5
  3. Bearing: base pressure <= allowable bearing capacity

Worked example - overturning of a wall, H = 5 m:
  Active thrust Pa = 69 kN at 1.67 m above base
  Overturning moment  M_ot = 69 * 1.67 = 115 kN.m
  Wall + backfill weight W = 260 kN acting 1.9 m from toe
  Resisting moment    M_r = 260 * 1.9 = 494 kN.m

  FS_ot = 494 / 115 = 4.3   >= 2.0   OK
```

The **sliding** check often governs and is the hardest to satisfy; a
**base key** (a downward projection) mobilizes extra passive resistance to
help. **Overturning** is checked about the toe. **Bearing** uses the
capacity theory from lesson four, watching for an eccentric, trapezoidal
pressure distribution under the base. A separate **global (slope) stability**
check makes sure the whole wall-and-soil block does not slide on a deep
surface - the subject of the next lesson.

```mermaid
graph TD
    THRUST["Active earth thrust"] --> WALL["Retaining wall"]
    WALL --> OT["Check overturning about toe"]
    WALL --> SL["Check sliding on base"]
    WALL --> BR["Check bearing under base"]
    WALL --> ST["Check structural strength"]
    OT --> SAFE["Wall is stable"]
    SL --> SAFE
    BR --> SAFE
    ST --> SAFE
```

Remember: choose the wall type by height and site (gravity, cantilever,
anchored), then prove it against overturning, sliding, and bearing - plus
its own structural strength and the global stability of the slope.
