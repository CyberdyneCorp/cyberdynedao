
# Relations, equations and units

Beyond pinning numbers, you can link dimensions with **equations** so one value
is computed from others. A global variable `wall = 2` and a relation
`pocket_depth = thickness - wall` mean the pocket floor tracks the wall as the
plate thickness changes. Equations turn a model into a small program.

Relations also enforce **engineering rules**: keep a fillet a fraction of a
thickness, hold a fastener clearance, or derive a bolt-circle radius from a
diameter. A driven dimension that is, say, 60% of a width changes whenever the
width does:

```plot
{"title": "Driven dimension from an equation (height = 0.6 * width)", "xLabel": "width (mm)", "yLabel": "driven height (mm)", "xRange": [0, 100], "yRange": [0, 70], "grid": true, "functions": [{"expr": "0.6*x", "label": "height = 0.6 * width", "color": "#2563eb"}]}
```

```python
# Global variables + relations evaluated in order (like a CAD equation set)
params = {"width": 80.0, "wall": 2.0, "thickness": 10.0}
params["height"]       = 0.6 * params["width"]          # relation
params["pocket_depth"] = params["thickness"] - params["wall"]
params["bolt_radius"]  = 0.5 * params["width"] - 8.0
print({k: round(v, 2) for k, v in params.items()})
```

Mind **units**: a model has a unit system (mm, inch) and equations must be
dimensionally consistent. Mixing units silently is a classic source of error —
keep a single system and treat angles in degrees or radians consistently.

```mermaid
flowchart LR
  GV["Global variables"] --> EQ["Equations / relations"]
  EQ --> DD["Driven dimensions"]
  DD --> MODEL["Model regenerates"]
  RULE["Engineering rule"] -.->|"encoded as"| EQ
```

**Next:** documenting and exchanging a parametric model.
