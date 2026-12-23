# Electric fields, stress & insulation

Insulation does not fail because of *voltage* — it fails because of **electric
field strength** (also called **dielectric stress**), measured in volts per metre
(or the practical kV/mm). For a uniform field between parallel plates a distance
$d$ apart,

$$E = \frac{V}{d}.$$

Every dielectric has a **breakdown strength** $E_b$ — the field above which it
stops insulating and conducts. Air is about $3\,\text{kV/mm}$, SF$_6$ gas around
$9$, oil and good polymers far higher.

Real geometry is rarely uniform. A sharp point or thin wire concentrates the
field. Around a cylindrical conductor of radius $r$ inside a sheath the field is
$E(x) \propto 1/x$, so it is **highest right at the conductor surface**:

```plot
{"title": "Field intensifies near a curved conductor (E ∝ 1/x)", "xLabel": "distance from conductor axis (relative)", "yLabel": "field strength E (relative)", "xRange": [0.3, 5], "yRange": [0, 4], "functions": [{"expr": "1/x", "label": "E(x) ∝ 1/x", "color": "#2563eb"}], "points": [{"x": 0.3, "y": 3.33, "label": "max stress at surface", "color": "#dc2626", "size": 7}]}
```

This is why HV hardware avoids sharp edges, uses **corona rings** and **grading**
to smooth the field, and why the *weakest point* of a design is wherever the field
is most concentrated — never the average. The engineer's job is to keep the
**peak** stress safely below $E_b$ everywhere.

**Next:** what actually happens when a gas breaks down.
