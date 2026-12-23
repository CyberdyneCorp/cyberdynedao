# One-way and two-way slabs

A **slab** is a plate-like member that carries load in bending to its
supports. How it spans depends on its **aspect ratio** - the ratio of the
longer span to the shorter span.

- **One-way slab** - supported on two opposite sides, or with the long
  span at least about **twice** the short span. It bends essentially in
  **one direction** (the short span), like a wide, shallow beam. Main steel
  runs across the short span; lighter **distribution steel** runs the other
  way to spread load and control shrinkage cracking.
- **Two-way slab** - supported on all four sides with a length-to-width
  ratio **below about 2**. It bends in **both directions**, sharing load
  between them, and needs main reinforcement in each direction.

The practical rule of thumb:

```text
Aspect ratio  Ly / Lx   (Ly = longer span, Lx = shorter span)

  Ly / Lx  >= 2   ->  one-way   (spans mainly the short direction)
  Ly / Lx  <  2   ->  two-way   (spans both directions)

One-way slab design (per metre strip, like a beam of width b = 1000 mm):
  w  = 8 kN/m^2 factored load,  Lx = 4.0 m, simply supported
  M  = w * Lx^2 / 8 = 8 * 4.0^2 / 8 = 16 kN.m per metre width
  Then design As per metre exactly like a beam with b = 1000 mm.

Minimum slab steel (shrinkage and temperature, ACI): about 0.0018 * b * h.
```

Design of a one-way slab is just beam design applied to a **1 metre wide
strip**. Two-way slabs are richer: moments are found by coefficient
methods, the direct-design method, yield-line analysis, or finite
elements, and the corners tend to lift and need extra reinforcement.

**Flat slabs** (supported directly on columns, no beams) are a common
two-way form; their critical check is **punching shear** around each
column, where the column can push through the slab.

```mermaid
graph TD
    SLAB["Slab spanning to supports"] --> RATIO{"Long span over short span"}
    RATIO -->|"two or more"| ONE["One way slab"]
    RATIO -->|"less than two"| TWO["Two way slab"]
    ONE --> STRIP["Design a one metre strip as a beam"]
    TWO --> BOTH["Reinforce both directions"]
    TWO --> PUNCH["Check punching shear at columns"]
```

Remember: the aspect ratio decides whether load runs one way or two;
one-way slabs are strip-beams, two-way slabs share load in both directions
and demand a punching-shear check at columns.
