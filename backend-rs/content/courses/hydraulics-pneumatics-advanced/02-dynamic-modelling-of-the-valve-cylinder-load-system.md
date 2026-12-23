
# Dynamic modelling of the valve-cylinder-load system

To design control we need a model. Three coupled relations describe an
electrohydraulic axis:

1. **Valve flow** (linearised about an operating point):
   $Q_L = K_q\,x_v - K_c\,p_L$, with flow gain $K_q$ and flow-pressure
   coefficient $K_c$.
2. **Cylinder continuity** with oil **compressibility** (bulk modulus $\beta$):
   $Q_L = A\,\dot{x} + \dfrac{V_t}{4\beta}\,\dot{p}_L + C_{tp}\,p_L$.
3. **Load dynamics**: $A\,p_L = m\ddot{x} + b\dot{x} + F_{load}$.

Combining them yields the dominant **hydraulic natural frequency**

$$\omega_h = \sqrt{\frac{4\beta A^2}{V_t\,m}},$$

the single most important dynamic limit of a hydraulic servo — it caps achievable
bandwidth and is set by the **stiffness of the trapped oil column**. Compliant
hoses or entrained air lower $\beta$ and wreck performance.

```plot
{"title": "Hydraulic resonance: response of the oil-column 2nd order", "xLabel": "time t (s)", "yLabel": "position (normalised)", "xRange": [0, 12], "yRange": [-1, 1], "grid": true, "functions": [{"expr": "exp(-0.2*x)*cos(3*x)", "label": "lightly damped wh", "color": "#dc2626"}]}
```

```python
import numpy as np
beta = 1.4e9       # Pa, oil bulk modulus
A = 1.96e-3        # m^2 piston area (50 mm bore)
Vt = 1.0e-3        # m^3 trapped volume
m = 500.0          # kg load
wh = np.sqrt(4*beta*A**2/(Vt*m))
print(f"omega_h = {wh:.0f} rad/s = {wh/2/np.pi:.1f} Hz")
```

**Next:** close the loop for position and force control.
