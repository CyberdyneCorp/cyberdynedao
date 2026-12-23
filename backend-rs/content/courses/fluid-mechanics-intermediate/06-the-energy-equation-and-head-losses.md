
# The energy equation and head losses

Bernoulli is energy with **no losses and no machines**. The engineering
**energy equation** restores both, written in head (metres) between sections 1
and 2:

$$\frac{p_1}{\rho g}+\frac{V_1^2}{2g}+z_1 + h_p = \frac{p_2}{\rho g}+\frac{V_2^2}{2g}+z_2 + h_t + h_L.$$

Here $h_p$ is **pump head added**, $h_t$ is **turbine head extracted**, and
$h_L$ is the total **head loss** (friction plus fittings). Pump power is
$P = \rho g Q\, h_p / \eta$.

Major (pipe friction) loss uses the **Darcy-Weisbach** equation, and minor
(fitting) losses use loss coefficients $K$:

$$h_L = f\,\frac{L}{D}\,\frac{V^2}{2g} + \sum K\,\frac{V^2}{2g}.$$

The **system curve** (required head vs flow) rises with $Q^2$; its intersection
with the **pump curve** is the operating point.

```plot
{"title": "Pump and system curves -> operating point", "xLabel": "flow Q (L/s)", "yLabel": "head H (m)", "xRange": [0, 10], "yRange": [0, 40], "grid": true, "functions": [{"expr": "35 - 0.3*x^2", "label": "pump curve", "color": "#2563eb"}, {"expr": "5 + 0.25*x^2", "label": "system curve", "color": "#dc2626"}]}
```

```python
rho, g, Q, hp, eta = 1000.0, 9.81, 0.05, 20.0, 0.7
P = rho*g*Q*hp/eta            # shaft power, W
print(f"Pump shaft power = {P/1000:.2f} kW")
```

**Next:** the full differential laws — the Navier-Stokes equations.
