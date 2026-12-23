
# Second moment of area & the parallel-axis theorem

The **second moment of area** (area moment of inertia) measures how an area is
distributed about an axis — it governs a beam's bending stiffness and a column's
buckling resistance:

$$I_x = \int y^2\,dA, \qquad I_y = \int x^2\,dA.$$

For a rectangle of width $b$, height $h$ about its centroid, $I = bh^3/12$. The
**cube** dependence on height is why beams are oriented tall: doubling depth
multiplies stiffness eightfold.

```plot
{"title": "Rectangular I vs height (b = 0.1 m)", "xLabel": "height h (m)", "yLabel": "I (m^4)", "xRange": [0, 0.4], "yRange": [0, 0.0005], "grid": true, "functions": [{"expr": "0.1*x^3/12", "label": "I = b h^3 / 12", "color": "#dc2626"}]}
```

The **parallel-axis theorem** shifts a moment of inertia from the centroid to a
parallel axis a distance $d$ away:

$$I = \bar{I} + A\,d^2.$$

This is what lets composite sections (I-beams, channels) be built up from
rectangles. The **product of inertia** $I_{xy}$ and the rotation of axes lead to
**principal axes** and a **Mohr's circle** identical in form to the stress circle.

```python
import numpy as np

# I-beam: two flanges + web, parallel-axis to the section centroid (here y=0).
def rect_I(b, h, d):           # I about an axis distance d from the rect centroid
    return b*h**3/12 + (b*h)*d**2
flange = rect_I(0.10, 0.02, 0.11)      # one flange, d to neutral axis
web    = rect_I(0.01, 0.20, 0.0)       # web straddles the axis
I_total = 2*flange + web
print(f"I about neutral axis = {I_total:.3e} m^4")
```

**Next:** computational statics — matrix methods and optimization.
