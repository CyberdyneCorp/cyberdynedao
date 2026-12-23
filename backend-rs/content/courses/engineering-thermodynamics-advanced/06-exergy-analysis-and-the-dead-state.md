
# Exergy analysis and the dead state

The first law counts energy quantity; the second law counts its **quality**.
**Exergy** (availability) is the maximum *useful work* obtainable as a system
comes to equilibrium with a reference **dead state** $(T_0, p_0)$ - usually the
environment.

For a flow stream, **specific flow exergy** is

$$\psi = (h - h_0) - T_0(s - s_0) + \tfrac{1}{2}V^2 + gz$$

Every real process *destroys* exergy in proportion to entropy generation - the
**Gouy-Stodola** relation:

$$\dot X_{dest} = T_0\,\dot S_{gen} \ge 0$$

This is the engineer's most powerful diagnostic: an exergy balance pinpoints
*where* the losses are (the combustor in a gas turbine, the heat exchanger pinch,
the throttle), so you fix what matters. **Second-law (exergetic) efficiency**
$\varepsilon = \dot X_{out}/\dot X_{in}$ compares against the reversible ideal,
not just energy in/out.

```mermaid
flowchart LR
  XIN[Exergy in] --> DEV[Component]
  DEV --> XOUT[Exergy out, useful]
  DEV --> XD[Exergy destroyed = T0*Sgen]
```

Exergy destruction grows linearly with entropy generation:

```plot
{"title": "Exergy destroyed vs entropy generated (T0 = 298 K)", "xLabel": "entropy generation Sgen (kJ/kg.K)", "yLabel": "exergy destroyed (kJ/kg)", "xRange": [0, 1.2], "yRange": [0, 360], "grid": true, "functions": [{"expr": "298*x", "label": "Xdest = T0*Sgen", "color": "#dc2626"}]}
```

```python
# Throttle valve exergy destruction (isenthalpic, ideal gas)
T0, R = 298.0, 0.287          # K, kJ/kg.K
p1, p2 = 800.0, 150.0         # kPa
s_gen = -R * (0.0) + R * (1.0) * 0.0  # placeholder
s_gen = R * ( (1.0) ) * 0.0   # for ideal gas isothermal throttle:
import math
s_gen = R * math.log(p1/p2)   # ds = -R ln(p2/p1) at constant h (ideal gas)
print(f"Sgen = {s_gen:.3f} kJ/kg.K,  Xdest = {T0*s_gen:.1f} kJ/kg")
```

**Next:** let a computer search the cycle design space - optimization.
