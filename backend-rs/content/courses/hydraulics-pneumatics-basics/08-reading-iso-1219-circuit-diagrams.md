
# Reading ISO 1219 circuit diagrams

Fluid-power schematics use the **ISO 1219** symbol standard — function-based, not
pictorial. Learning a few conventions lets you read any circuit.

- **Lines**: solid = working (pressure) line; dashed = pilot/control line; the
  reservoir is drawn as an open rectangle.
- **Pumps/motors**: a circle with a triangle pointing **out** (pump) or **in**
  (motor); a solid arrow through the circle means variable displacement.
- **Valves**: rectangular boxes, one **box per position**; ports labelled
  P (pressure), T (tank), A/B (actuators). A 4/3 valve has 4 ports and 3 boxes.
- **Actuators**: a rectangle with a rod; double lines on the rod end indicate a
  double-acting cylinder.

A valve is named by **ports / positions**: a **4/2** has 4 ports, 2 positions; a
**4/3** adds a centre position (often closed, tandem or float centre).

```mermaid
flowchart TB
  P["Pump (circle + outward triangle)"] --> RV["Relief valve to tank"]
  P --> DCV["4/3 directional valve (P, T, A, B)"]
  DCV -->|A| CAP["Cylinder cap side"]
  DCV -->|B| ROD["Cylinder rod side"]
  CAP --- ROD
  DCV --> T["Tank"]
```

```plot
{"title": "Valve naming: ports and positions seen in this course", "xLabel": "positions", "yLabel": "ports", "xRange": [1, 4], "yRange": [2, 5], "grid": true, "functions": [{"expr": "x", "label": "more positions -> more functions", "color": "#16a34a"}]}
```

Reading top-to-bottom (source -> control -> actuator -> return) makes even a busy
schematic tractable.

**Next:** prove your fluid-power basics.
