# Detailing of reinforcement

A correct calculation still fails if the bars are badly arranged.
**Detailing** turns the required steel area into buildable, durable,
force-transferring reinforcement. It is where many real-world failures
originate.

Key detailing controls:

- **Concrete cover** - the clear concrete between the outermost bar and the
  surface. It protects steel from **corrosion** and provides fire
  resistance and bond. Cover grows with exposure aggressiveness (NBR 6118
  environmental classes I to IV); an interior slab may use ~20 mm, a marine
  structure much more.
- **Bar spacing** - minimum clear spacing lets the largest aggregate and
  the concrete flow around the bars (good compaction); maximum spacing
  limits crack widths and keeps steel effective.
- **Laps (splices)** - bars come in finite lengths, so they are spliced by
  overlapping (a **lap length**) or by mechanical/welded couplers. Lap
  length is driven by the same bond mechanics as anchorage; laps are
  staggered so not all bars splice at the same section.
- **Anchorage and hooks** - bars must be anchored past the point they are
  no longer needed; standard **90 or 180 degree hooks** develop force in a
  short length near supports.
- **Curtailment** - bars can be stopped where the moment no longer needs
  them, but only after extending a code-required distance past that point
  so bond and shear are respected.
- **Stirrup detailing** - closed ties with proper hooks (often 135 degrees
  into the core) confine the concrete and restrain longitudinal bars,
  which is essential in seismic regions.

```text
Minimum cover guidance (NBR 6118, characteristic examples):
  Class I  (rural, dry)          slabs ~20 mm   beams/columns ~25 mm
  Class II (urban)               slabs ~25 mm   beams/columns ~30 mm
  Class III(marine, industrial)  slabs ~35 mm   beams/columns ~40 mm
  Class IV (aggressive, tidal)   slabs ~45 mm   beams/columns ~50 mm

Clear bar spacing (typical minimum):
  s_min >= the largest of:  bar diameter,  20 mm,  1.2 * max aggregate size
```

The detailer's job is to satisfy all of these at once: enough cover for
durability, enough spacing for compaction, enough lap and anchorage for
force transfer, and stirrups that confine the core.

```mermaid
graph TD
    AS["Required steel from calculation"] --> COVER["Cover for durability and fire"]
    AS --> SPACE["Spacing for compaction and cracks"]
    AS --> LAP["Laps and couplers to splice bars"]
    AS --> ANCH["Anchorage and hooks at ends"]
    AS --> STIR["Stirrup hooks confine the core"]
    COVER --> BUILD["Buildable durable detail"]
    SPACE --> BUILD
    LAP --> BUILD
    ANCH --> BUILD
    STIR --> BUILD
```

Remember: detailing is not an afterthought - cover, spacing, laps,
anchorage and stirrup hooks are what let the calculated steel actually
work in the real structure.
