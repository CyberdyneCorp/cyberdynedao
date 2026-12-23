
# Thermal resistance networks

The electrical analogy generalizes beyond plane walls. **Radial conduction**
through a cylindrical pipe wall of inner/outer radii $r_1, r_2$ and length $L$
has resistance

$$R_{cyl} = \frac{\ln(r_2/r_1)}{2\pi k L},$$

and a spherical shell has $R_{sph} = (1/r_1 - 1/r_2)/(4\pi k)$. Resistances in
**series** add; resistances in **parallel** combine reciprocally — useful when
heat can take two paths (e.g. a stud and the insulation beside it in a wall).

A subtlety for pipes: adding insulation increases conduction resistance but also
the outer area, *lowering* convection resistance. Below the **critical radius**
$r_c = k_{ins}/h$, adding insulation can actually *raise* heat loss — important
for thin wires and small tubes.

```plot
{"title": "Total resistance vs insulation outer radius (critical radius)", "xLabel": "outer radius r (units of r_c)", "yLabel": "total resistance (relative)", "xRange": [0.2, 3], "yRange": [0, 5], "grid": true, "functions": [{"expr": "log(x)+1/x", "label": "R_cond + R_conv (min at r_c)", "color": "#2563eb"}]}
```

```python
import numpy as np

def R_cyl(r1, r2, k, L):
    return np.log(r2 / r1) / (2 * np.pi * k * L)

def R_conv(r, h, L):
    return 1.0 / (h * 2 * np.pi * r * L)

k_ins, h, L = 0.05, 5.0, 1.0
r_c = k_ins / h                  # critical radius of insulation
print(f"critical radius r_c = {r_c*1000:.1f} mm")
```

**Next:** extended surfaces — fins — to beat the convection bottleneck.
