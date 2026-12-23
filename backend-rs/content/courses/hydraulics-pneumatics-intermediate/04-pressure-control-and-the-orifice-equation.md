
# Pressure control and the orifice equation

**Pressure-control valves** set or limit pressure. The **relief valve** is the
safety limit (opens at a cracking pressure to dump excess flow to tank); a
**pressure-reducing valve** holds a lower secondary pressure for a sub-circuit; a
**sequence valve** triggers a second action once a pressure threshold is reached.

The physics behind every restriction is the **orifice (Bernoulli) equation** —
flow through an opening of area $A_o$ across pressure drop $\Delta p$:

$$Q = C_d\,A_o\sqrt{\frac{2\,\Delta p}{\rho}}.$$

$C_d\approx 0.6$-$0.7$ is the discharge coefficient. The square-root law is
central: flow scales with $\sqrt{\Delta p}$, so doubling flow needs **four times**
the pressure drop. This is also why a fixed orifice makes a load-sensitive (not
load-independent) flow control.

```plot
{"title": "Orifice flow vs pressure drop (square-root law)", "xLabel": "pressure drop dp (bar)", "yLabel": "flow Q (L/min)", "xRange": [0, 100], "yRange": [0, 60], "grid": true, "functions": [{"expr": "6*sqrt(x)", "label": "Q ~ sqrt(dp)", "color": "#2563eb"}]}
```

```python
import math
Cd = 0.65
d = 2e-3                       # orifice diameter, m
A = math.pi*d**2/4
rho = 870.0                    # hydraulic oil, kg/m^3
dp = 50e5                      # Pa (50 bar)
Q = Cd*A*math.sqrt(2*dp/rho)   # m^3/s
print(f"Q = {Q*6e4:.2f} L/min through a {d*1000:.0f} mm orifice")
```

**Next:** sizing the actuator — cylinder force and speed.
