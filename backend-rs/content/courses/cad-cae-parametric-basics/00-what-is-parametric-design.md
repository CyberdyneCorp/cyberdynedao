
# What is parametric design?

**Parametric design** means the geometry is not drawn once and frozen — it is
*defined by parameters* (named dimensions and relations) so that changing a
number regenerates the whole model. A bracket whose hole spacing is driven by a
variable `pitch` updates everywhere the instant you edit `pitch`. The model
captures *design intent*, not just a final shape.

Contrast this with **direct (explicit) modelling**, where you push and pull
geometry that has no history. Direct editing is fast for one-off tweaks;
parametric modelling pays off when a design must be revised many times or
re-used as a family of variants.

The value grows with the number of revisions: redrawing costs scale with each
change, while a parametric edit is nearly free once the model is built.

```plot
{"title": "Effort vs number of design revisions: redraw vs parametric edit", "xLabel": "number of revisions", "yLabel": "cumulative effort (relative)", "xRange": [0, 10], "yRange": [0, 12], "grid": true, "functions": [{"expr": "1.2*x", "label": "redraw each time", "color": "#dc2626"}, {"expr": "2 + 0.1*x", "label": "build once + parametric edits", "color": "#16a34a"}]}
```

```mermaid
flowchart LR
  P["Parameters - pitch, dia, thickness"] -->|"drive"| M["Model definition"]
  M --> G["Generated geometry"]
  EDIT["Edit a parameter"] -->|"regenerate"| G
  G --> V["Variant / family"]
```

Modern tools — SOLIDWORKS, Creo, NX, CATIA, Fusion 360, Onshape — are all
parametric at heart, with optional direct-edit modes.

**Next:** the constraints that make a sketch behave predictably.
