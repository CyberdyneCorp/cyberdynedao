# Geological structures

Rock masses are rarely intact blocks. Over geological time, tectonic
forces bend and break them, leaving **structures** - and in most rock,
the strength of the *mass* is governed not by the intact rock but by
these **discontinuities**: the planes along which it is weak.

The main structures:

- **Folds** - layers bent by compression. An upfold is an **anticline**,
  a downfold a **syncline**. Folding tilts beds and can concentrate
  fracturing at the sharply curved hinges.
- **Faults** - fractures along which the two sides have **moved
  relative to each other**. Normal faults (extension), reverse/thrust
  faults (compression) and strike-slip faults (sideways). Faults are
  crushed, weak, water-bearing zones and may be seismically active.
- **Joints** - fractures with **no** relative movement, usually in
  regular sets. They are the most common discontinuity and control how
  a rock mass drains, weathers and fails.
- **Bedding** and **foliation** - the layering in sedimentary and
  metamorphic rock, themselves planes of weakness.

A discontinuity is described by its **orientation**, given as **dip and
dip direction**: the dip is the steepest angle the plane makes with
horizontal, the dip direction the compass bearing it slopes toward.

```text
Orientation example (dip / dip direction):
  Joint set 1:  75 / 090   steep, dipping east
  Joint set 2:  30 / 250   shallow, dipping WSW
  Bedding:      10 / 180    gently south

Rule of thumb for a rock slope:
  a plane that "daylights" (dips out of the face) at an
  angle steeper than its friction angle can slide.
```

If a joint dips out of a cut slope more steeply than the friction along
it, the block above can slide - the basis of **kinematic** slope
analysis. That is why mapping orientations, not just rock type, is
essential.

```mermaid
graph TD
    STRESS["Tectonic stress"] --> FOLD["Folds anticline and syncline"]
    STRESS --> FAULT["Faults with movement"]
    STRESS --> JOINT["Joints no movement"]
    FOLD --> DISC["Discontinuities in the rock mass"]
    FAULT --> DISC
    JOINT --> DISC
    DISC --> BEHAV["Mass strength and slope stability"]
```

Remember: the rock mass is only as strong as its discontinuities - map
their orientation, spacing and condition, because they, not the intact
rock, usually decide how it fails.
