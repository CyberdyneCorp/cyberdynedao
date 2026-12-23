
# Distributed loads & hydrostatic pressure

Real loads are rarely points. A **distributed load** $w(x)$ (N/m) is replaced for
equilibrium by a single **resultant** equal to the area under the load curve,
acting through the **centroid** of that area:

$$R = \int_0^L w(x)\,dx, \qquad \bar{x} = \frac{1}{R}\int_0^L x\,w(x)\,dx.$$

A uniform load $w_0$ over length $L$ gives $R = w_0 L$ at midspan; a triangular
load gives $R = \tfrac{1}{2} w_0 L$ at $\tfrac{2}{3} L$ from the zero end.

**Hydrostatic pressure** is the classic linearly varying load: pressure grows
with depth as $p = \rho g h$, so a submerged wall feels a triangular pressure
distribution:

```plot
{"title": "Hydrostatic pressure vs depth (water)", "xLabel": "depth h (m)", "yLabel": "pressure p (kPa)", "xRange": [0, 10], "yRange": [0, 100], "grid": true, "functions": [{"expr": "9.81*x", "label": "p = rho g h (kPa)", "color": "#2563eb"}]}
```

The resultant force on the wall and its line of action by numerical integration:

```python
import numpy as np

rho, g, H, b = 1000.0, 9.81, 5.0, 2.0     # water, depth (m), wall width (m)
h = np.linspace(0, H, 501)
p = rho * g * h                            # Pa, increasing with depth
w = p * b                                  # N/m along the wall
R = np.trapz(w, h) if hasattr(np, "trapz") else np.trapezoid(w, h)
hbar = (np.trapezoid(h*w, h)) / R          # depth of resultant
print(f"Resultant = {R/1e3:.1f} kN at depth {hbar:.2f} m")
```

The resultant acts at $\tfrac{2}{3}H$ — the centroid of the triangular pressure
prism — a result every dam and tank wall design relies on.

**Next:** the second moment of area and Mohr's circle.
