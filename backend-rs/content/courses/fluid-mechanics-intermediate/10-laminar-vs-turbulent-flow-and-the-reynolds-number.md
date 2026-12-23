
# Laminar vs turbulent flow and the Reynolds number

The **Reynolds number** is the ratio of inertial to viscous forces and sets the
flow regime:

$$\mathrm{Re} = \frac{\rho V D}{\mu} = \frac{V D}{\nu}.$$

In a pipe, flow is **laminar** for $\mathrm{Re}\lesssim 2300$ (smooth, ordered,
parabolic profile), **transitional** near 2300-4000, and **turbulent** above
$\approx 4000$ (chaotic eddies, flatter mean profile, much higher mixing and
wall friction). Osborne Reynolds' 1883 dye experiment first revealed the
transition.

For laminar pipe flow the **friction factor** has a clean closed form,
$f = 64/\mathrm{Re}$; in turbulent flow it depends on Reynolds number and
relative roughness (the Moody chart, next course).

```plot
{"title": "Laminar friction factor f = 64/Re", "xLabel": "Reynolds number Re", "yLabel": "friction factor f", "xRange": [200, 2300], "yRange": [0, 0.35], "grid": true, "functions": [{"expr": "64/x", "label": "f = 64/Re (laminar)", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  Re["Compute Re = rho V D / mu"] --> L["Re < 2300: laminar"]
  Re --> T["2300-4000: transitional"]
  Re --> U["Re > 4000: turbulent"]
```

```python
rho, V, D, mu = 1000.0, 1.5, 0.05, 1.0e-3
Re = rho*V*D/mu
regime = "laminar" if Re < 2300 else "turbulent" if Re > 4000 else "transitional"
print(f"Re = {Re:.0f} -> {regime}")
```

**Next:** prove what you have learned.
