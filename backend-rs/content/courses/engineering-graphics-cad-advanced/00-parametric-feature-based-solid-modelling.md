
# Parametric feature-based solid modelling

Modern CAD (SOLIDWORKS, Creo, NX, CATIA, Fusion 360, Onshape) is **parametric**
and **feature-based**. A model is a *history tree* of features — extrude, revolve,
fillet, pattern — each driven by **dimensions and constraints (parameters)**.
Change a parameter and the model **regenerates**: design intent is captured, not
just final geometry.

The base is a **2D sketch** governed by geometric constraints (coincident,
parallel, tangent) and dimensional ones. A sketch is **fully defined** when its
degrees of freedom reach zero:

$$\text{DOF} = 2 N_{\text{points}} - N_{\text{constraints}} = 0.$$

Under-constrained sketches drag unpredictably; over-constrained ones throw
conflicts.

```mermaid
flowchart LR
  S["2D Sketch + constraints"] --> F1["Extrude (base feature)"]
  F1 --> F2["Cut / Revolve"]
  F2 --> F3["Fillet / Chamfer"]
  F3 --> F4["Pattern / Mirror"]
  F4 --> SOLID["Solid body"]
  P["Parameters d1, d2, ..."] -.->|"drive"| F1
  P -.->|"edit -> regenerate"| SOLID
```

```python
# A toy parametric model: volume of a flanged boss regenerates from parameters
import numpy as np

def boss_volume(d_outer, d_bore, height):
    r_o, r_i = d_outer / 2, d_bore / 2
    return np.pi * (r_o**2 - r_i**2) * height   # mm^3

print(round(boss_volume(40, 20, 30), 1))   # 28274.3
print(round(boss_volume(50, 20, 30), 1))   # edit d_outer -> regenerates: 49480.1
```

Good design intent means edits propagate sensibly — fully defined sketches,
meaningful feature order, references to stable geometry rather than fragile edges.

**Next:** assembling parts with mates and tracking assembly degrees of freedom.
