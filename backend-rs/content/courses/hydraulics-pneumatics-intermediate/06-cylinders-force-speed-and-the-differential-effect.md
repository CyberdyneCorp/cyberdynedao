
# Cylinders: force, speed and the differential effect

A **double-acting cylinder** has unequal areas because the rod occupies part of
the rod-side annulus. Let bore area be $A_p=\pi D^2/4$ and rod-side area
$A_a = A_p - \pi d^2/4$. Then:

- **Extend force**: $F_{ext} = p\,A_p$ (full bore pushed).
- **Retract force**: $F_{ret} = p\,A_a$ (smaller area, less force).
- **Extend speed**: $v_{ext} = Q/A_p$; **retract speed**: $v_{ret} = Q/A_a$
  (faster, because less volume to fill).

This area asymmetry is the **differential** effect. In a **regenerative** circuit
the rod-side oil is fed back to the cap side, so the effective area is just the
**rod cross-section** $\pi d^2/4$ — giving fast extension at reduced force, useful
for rapid approach before a work stroke.

Long cylinders must also be checked for **buckling** (Euler) and the rod sized
accordingly.

```plot
{"title": "Extend vs retract force (100 mm bore, 56 mm rod)", "xLabel": "pressure p (bar)", "yLabel": "force F (kN)", "xRange": [0, 200], "yRange": [0, 160], "grid": true, "functions": [{"expr": "0.785*x", "label": "extend F = p*A_bore", "color": "#2563eb"}, {"expr": "0.539*x", "label": "retract F = p*A_annulus", "color": "#dc2626"}]}
```

```python
import math
D, d = 0.100, 0.056           # bore, rod (m)
Ap = math.pi*D**2/4
Aa = Ap - math.pi*d**2/4
p, Q = 160e5, 40/6e4          # 160 bar, 40 L/min in m^3/s
print(f"F_ext={p*Ap/1e3:.1f} kN, F_ret={p*Aa/1e3:.1f} kN")
print(f"v_ext={Q/Ap:.3f} m/s, v_ret={Q/Aa:.3f} m/s")
```

**Next:** combining components into speed-controlled circuits.
