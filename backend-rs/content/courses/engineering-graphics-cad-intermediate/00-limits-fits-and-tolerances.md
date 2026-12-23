
# Limits, fits and tolerances

No part is perfect, so every dimension has a **tolerance** — a permissible range.
The **limits** are the maximum and minimum acceptable sizes; their difference is
the tolerance $T = D_{\max} - D_{\min}$. The ISO 286 system standardizes this
with **IT grades** (IT01–IT18): the tolerance magnitude scales with the
standard tolerance unit $i$ (in micrometres) as

$$i = 0.45\,\sqrt[3]{D} + 0.001\,D \quad (D \text{ in mm}),$$

with each grade a fixed multiple of $i$. Coarser grades give larger tolerances
for larger parts, which is why $T$ grows with nominal size:

```plot
{"title": "ISO standard tolerance unit i vs nominal size", "xLabel": "nominal diameter D (mm)", "yLabel": "tolerance unit i (micrometres)", "xRange": [1, 100], "yRange": [0, 3], "grid": true, "functions": [{"expr": "0.45*(x)^(1/3) + 0.001*x", "label": "i = 0.45 D^(1/3) + 0.001 D", "color": "#2563eb"}]}
```

A **fit** is the relationship between a hole and a shaft. **Clearance** fits
always leave a gap, **interference** fits always overlap (press fits), and
**transition** fits may do either. The **hole-basis** system fixes the hole's
lower limit at nominal and varies the shaft (e.g. H7/g6 clearance, H7/p6
interference).

```python
import numpy as np

# Hole 25 H7 (+0/+0.021), shaft 25 g6 (-0.007/-0.020) -> clearance fit
hole = (25.000, 25.021)   # (min, max)
shaft = (25.000 - 0.020, 25.000 - 0.007)
max_clearance = hole[1] - shaft[0]   # 0.041 mm
min_clearance = hole[0] - shaft[1]   # 0.007 mm
print(round(min_clearance, 3), round(max_clearance, 3))  # 0.007 0.041
```

**Next:** why coordinate tolerancing alone is not enough — the case for GD&T.
