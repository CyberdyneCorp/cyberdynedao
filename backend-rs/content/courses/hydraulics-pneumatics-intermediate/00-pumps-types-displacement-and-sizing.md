
# Pumps: types, displacement and sizing

A **positive-displacement** pump traps a fixed volume per revolution and is the
heart of every hydraulic power unit (centrifugal pumps cannot build the needed
pressure). The key parameter is **displacement** $D$ (cm$^3$/rev). Ideal flow is

$$Q = D\,n\,\eta_v,$$

with speed $n$ (rev/s) and **volumetric efficiency** $\eta_v$ (leakage past
clearances rises with pressure). Required **input torque** and power are

$$T = \frac{D\,\Delta p}{2\pi\,\eta_m},\qquad P_{in} = \frac{p\,Q}{\eta_t},\quad \eta_t=\eta_v\eta_m.$$

The three families trade cost, pressure and noise:

- **Gear** — cheap, robust, ~250 bar, fixed displacement.
- **Vane** — quiet, mid pressure, can be variable.
- **Piston** (axial/radial) — highest pressure (up to ~400 bar), best efficiency,
  swash-plate **variable displacement** for flow control.

```plot
{"title": "Pump flow vs speed at three displacements", "xLabel": "shaft speed n (rev/s)", "yLabel": "flow Q (L/min)", "xRange": [0, 30], "yRange": [0, 90], "grid": true, "functions": [{"expr": "0.06*x*0.95*10", "label": "small D", "color": "#16a34a"}, {"expr": "0.06*x*0.95*30", "label": "medium D", "color": "#2563eb"}, {"expr": "0.06*x*0.95*60", "label": "large D", "color": "#dc2626"}]}
```

```python
D = 32e-6          # m^3/rev (32 cc/rev)
n = 1450/60.0      # rev/s
eta_v, eta_m = 0.95, 0.92
dp = 200e5         # Pa (200 bar)
Q = D*n*eta_v                 # m^3/s
T = D*dp/(2*3.14159*eta_m)    # N.m
print(f"Q = {Q*6e4:.1f} L/min, input torque = {T:.1f} N.m")
```

**Next:** the valves that direct and switch the flow.
