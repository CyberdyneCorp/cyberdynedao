
# Datums and the datum reference frame

A **datum** is a theoretically exact reference — a point, axis or plane —
established from a real, imperfect **datum feature** on the part. To measure
orientation and location repeatably you need to fully constrain the part's six
**degrees of freedom** (three translations, three rotations). This is done with a
**datum reference frame (DRF)**: three mutually perpendicular planes.

The classic 3-2-1 rule sets up the frame for a prismatic part:

- **Primary datum (A)** — first contact, three high points, removes 3 DOF (one
  translation, two rotations).
- **Secondary datum (B)** — two points, removes 2 DOF.
- **Tertiary datum (C)** — one point, removes the last 1 DOF.

$$3 + 2 + 1 = 6 \text{ degrees of freedom fully constrained.}$$

```mermaid
flowchart LR
  PART["Part with 6 DOF"] --> A["Datum A - 3 points -> -3 DOF"]
  A --> B["Datum B - 2 points -> -2 DOF"]
  B --> C["Datum C - 1 point -> -1 DOF"]
  C --> DRF["Fully constrained DRF (0 DOF)"]
```

Order matters: the **primary** datum is most functionally important and contacts
first; reversing the order changes how the part seats and therefore the measured
results. Datums are how a measurement made anywhere reproduces the design intent.

```plot
{"title": "Degrees of freedom remaining as datums are applied (3-2-1)", "xLabel": "datums applied", "yLabel": "DOF remaining", "xRange": [0, 3], "yRange": [0, 6], "grid": true, "functions": [{"expr": "6 - (3*x - (x>1)*0)", "label": "constrained progression", "color": "#2563eb"}]}
```

**Next:** material condition modifiers and the bonus tolerance they unlock.
