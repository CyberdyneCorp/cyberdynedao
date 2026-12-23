
# Multiview drawings and view selection

A glass box surrounds the object; project each face onto the nearest pane, then
unfold the box into the plane of the paper. This yields the **six principal
views** (front, top, bottom, left, right, rear). In practice three views —
front, top, right — fully describe most prismatic parts.

Choose the **front view** as the one showing the most characteristic shape and
the fewest hidden lines, usually the natural functioning or machining
orientation. Width carries across between front and top; depth transfers from top
to side via a 45° miter line, keeping all views in alignment.

```mermaid
flowchart TB
  TOP["TOP view"]
  FRONT["FRONT view"]
  RIGHT["RIGHT-side view"]
  TOP -->|"width aligns"| FRONT
  FRONT -->|"height aligns"| RIGHT
  TOP -.->|"depth via 45 miter"| RIGHT
```

The number of views is an economy: include only as many as remove all ambiguity.
A cylinder needs two; a sphere needs one plus a note. Over-drawing wastes effort,
under-drawing leaves the part undefined. The relationship between necessary views
and feature complexity is roughly monotonic:

```plot
{"title": "Views required vs feature complexity", "xLabel": "feature complexity (count)", "yLabel": "views needed", "xRange": [0, 10], "yRange": [0, 6], "grid": true, "functions": [{"expr": "1 + log(1+x)", "label": "views = 1 + ln(1+complexity)", "color": "#16a34a"}]}
```

**Next:** revealing interior features with sectional and auxiliary views.
