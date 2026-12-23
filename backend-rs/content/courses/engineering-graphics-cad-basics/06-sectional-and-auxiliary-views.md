
# Sectional and auxiliary views

Hidden lines clutter complex interiors. A **section view** imagines a cutting
plane slicing the part; the near half is removed and exposed solid faces are
filled with **hatching** (section lining) at 45°, spaced for the material. The
cutting-plane line and arrows in an adjacent view show where the cut is taken and
the viewing direction.

Common types: **full section** (plane passes entirely through), **half section**
(one quarter removed, showing inside and outside), **offset section** (stepped
plane catching several features), **broken-out** (local), and **revolved/removed**
sections for ribs and spokes. Webs and ribs are **not** hatched when the plane
passes along them, to avoid implying a solid disk.

An **auxiliary view** projects onto a plane *parallel to an inclined surface* so
that surface appears in true size and shape — impossible in any principal view.
You project perpendicular to the slanted face and transfer the depth dimension.

```mermaid
flowchart LR
  PART["Part with inclined / interior feature"] --> Q{"What to show?"}
  Q -->|"interior"| SEC["Section view - cut + hatch"]
  Q -->|"true shape of slanted face"| AUX["Auxiliary view - project normal to face"]
  SEC --> FULL["full / half / offset / broken-out"]
```

```plot
{"title": "Hatch line spacing vs section area (keep ~constant density)", "xLabel": "section area (cm^2)", "yLabel": "recommended spacing (mm)", "xRange": [0, 50], "yRange": [0, 6], "grid": true, "functions": [{"expr": "1.5 + 0.07*x", "label": "spacing guide", "color": "#2563eb"}]}
```

**Next:** placing dimensions so the part can actually be made.
