
# Features and the design tree

A solid is built from **features** applied in order: a base **extrude** or
**revolve**, then **cut**, **fillet**, **chamfer**, **shell**, **hole**,
**pattern** and **mirror**. Each feature references earlier geometry and is
recorded in the **feature (history) tree**. Editing a feature and pressing
*regenerate* replays the tree from that point downward.

The tree *is* the design intent. The order matters: a fillet placed before a
pattern is repeated by the pattern; placed after, it is not. References should
point at stable geometry (origin planes, named features) rather than fragile
edges that vanish when an upstream feature changes — the cause of the dreaded
**rebuild error**.

```mermaid
flowchart LR
  SK["Sketch + constraints"] --> EX["Extrude - base"]
  EX --> CUT["Cut - pocket"]
  CUT --> HOLE["Hole feature"]
  HOLE --> FIL["Fillet"]
  FIL --> PAT["Pattern"]
  PAT --> BODY["Solid body"]
  PARAM["Parameters"] -.->|"drive + regenerate"| BODY
```

A parameter edit propagates down the tree; the model recomputes a new solid. A
simple parametric volume regenerates from its driving dimensions:

```python
import numpy as np

def plate_volume(length, width, thickness, hole_dia, n_holes):
    gross = length * width * thickness
    holes = n_holes * np.pi * (hole_dia / 2) ** 2 * thickness
    return gross - holes          # mm^3

print(round(plate_volume(120, 60, 8, 10, 4), 1))   # 55089.4
print(round(plate_volume(150, 60, 8, 10, 4), 1))   # edit length -> regenerates
```

**Next:** why a fully defined, well-ordered model is robust to change.
