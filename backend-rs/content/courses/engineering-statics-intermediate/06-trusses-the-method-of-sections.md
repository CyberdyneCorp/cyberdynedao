
# Trusses: the method of sections

When only a few specific member forces are wanted, the **method of sections** is
faster than joints. You make an imaginary cut through the truss (slicing at most
three unknown members), treat one side as a rigid body, and apply the **three**
rigid-body equations — including $\sum M = 0$ about a clever point.

The trick: take moments about the intersection of two of the three cut members,
so the moment equation contains **only the third unknown** and solves it
directly.

```mermaid
flowchart TB
  A["Find reactions"] --> B["Cut <= 3 unknown members"]
  B --> C["Keep one free-body side"]
  C --> D["Sum M about intersection of two cut members"]
  D --> E["One member force directly"]
  E --> F["Sum Fx, Sum Fy for the rest"]
```

For a Pratt or Warren bridge truss of depth $h$ under a panel load $P$ at a lever
arm $x$, a top chord found by moments is $F = P x / h$. The force scales inversely
with truss depth — deeper trusses carry the same moment with less chord force:

```plot
{"title": "Chord force vs truss depth (P*x = 40 kN*m)", "xLabel": "truss depth h (m)", "yLabel": "chord force (N)", "xRange": [0.5, 5], "yRange": [0, 80000], "grid": true, "functions": [{"expr": "40000/x", "label": "F = M / h", "color": "#2563eb"}]}
```

Method of sections and method of joints are complementary: sections for a quick
look at a few critical members, joints for a full enumeration.

**Next:** frames and machines, where members carry more than axial force.
