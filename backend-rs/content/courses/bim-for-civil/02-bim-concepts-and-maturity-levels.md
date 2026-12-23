# BIM concepts and maturity levels

At its core, BIM replaces the drawing with the **model**: instead of lines
on a sheet, you place **objects** - a wall, a pile, a manhole - that know
what they are and carry **attributes** (material, dimensions, load rating,
cost code). Drawings, schedules and reports are then *views* generated
from that single model, so they stay consistent.

Maturity is commonly described as **levels 0 to 3**, popularized by the UK
BIM programme:

- **Level 0** - unmanaged 2D CAD, paper-based exchange. No collaboration.
- **Level 1** - managed CAD in 2D or 3D, a shared standard and file naming,
  but models are not yet combined across disciplines.
- **Level 2** - each discipline authors its own 3D model; they are exchanged
  in a common format (IFC) and federated for coordination. Information is
  managed to a standard. This is the current baseline for most tenders.
- **Level 3** - a single shared model in an open, cloud environment, worked
  on collaboratively in real time. The direction of travel.

The word "dimensions" also grows: **3D** geometry, **4D** time, **5D**
cost, and often **6D** operation/facility management.

```mermaid
graph LR
    L0["Level 0 paper 2D CAD"] --> L1["Level 1 managed CAD"]
    L1 --> L2["Level 2 federated IFC models"]
    L2 --> L3["Level 3 shared open model"]
    L2 --> DIMS["3D 4D 5D 6D data"]
```

A simple attribute record shows why the model beats the drawing - the same
object can answer geometry, cost and scheduling questions at once:

```text
Object: Bored pile P-14
  Type            : Reinforced concrete bored pile
  Diameter        : 800 mm
  Length          : 18.0 m
  Concrete class  : C30/37
  Cost code       : 03-31-00
  Planned pour    : 2026-03-14 (linked to schedule task E-210)
```

Remember: BIM is model-first. Get the objects and their data right and the
drawings, quantities and schedules follow automatically.
