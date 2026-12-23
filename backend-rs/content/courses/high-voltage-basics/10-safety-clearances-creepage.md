# Safety, clearances & creepage

High voltage is unforgiving, so safety is engineered into geometry and procedure,
not left to luck.

Two distances govern insulation in air:

- **Clearance** — the shortest distance **through air** between two conductors (or
  conductor and earth). It must exceed what the air can hold at the worst-case
  overvoltage, with margin.
- **Creepage** — the shortest distance **along the surface** of a solid insulator.
  Surfaces collect pollution, salt and moisture that let current track along them,
  so creepage must be **longer** than clearance — especially in dirty or coastal
  environments (specified as a **creepage distance** per kV by pollution class).

Operational safety rests on the rule of **isolate, lock-out and earth before you
touch**: a de-energised line still holds dangerous stored charge and can be
re-energised by induction or error, so it is **bonded to earth** before work.
Minimum **approach distances** keep workers outside the flashover zone, and
**arc-flash** energy — not just shock — drives protective clothing.

The hierarchy of protection is simple to state and absolute in practice:

```mermaid
flowchart TB
  ISO["isolate / open the source"] --> LOCK["lock-out, tag-out"]
  LOCK --> TEST["test for dead"]
  TEST --> EARTH["apply earths"]
  EARTH --> WORK["work safely"]
```

Get the clearances, creepage and the dead-test-earth sequence right and high
voltage is routine; skip one and it is fatal.

**Next:** test what you've learned.
