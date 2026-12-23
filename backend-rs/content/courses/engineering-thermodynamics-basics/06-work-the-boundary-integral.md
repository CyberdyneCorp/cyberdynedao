
# Work: the boundary integral

**Work** is energy transfer driven by a force acting through a distance - the
organised, "useful" form. For a closed system whose volume changes against
pressure, the **boundary (p-dV) work** is

$$W = \int_{1}^{2} p \, dV$$

so on a **p-v diagram the work is the area under the process curve**. Sign
convention (engineering): work *done by* the system is positive.

```plot
{"title": "p-V work = area under the process path", "xLabel": "volume V (m^3)", "yLabel": "pressure p (kPa)", "xRange": [0.2, 1.5], "yRange": [0, 400], "grid": true, "functions": [{"expr": "120/x", "label": "isothermal pV=const", "color": "#2563eb"}]}
```

Special cases:

- **Isobaric** ($p$ const): $W = p(V_2 - V_1)$.
- **Isothermal ideal gas**: $W = mRT \ln(V_2/V_1)$.
- **Polytropic** ($pV^n = C$): $W = (p_2 V_2 - p_1 V_1)/(1-n)$ for $n \neq 1$.

Work is a **path function**, not a property: it depends on *how* you get from 1
to 2, not just the endpoints. That is why we write $\delta W$ (inexact
differential), never $dW$.

```python
import numpy as np
# Isothermal compression of 1 kg air, T=300 K, V1=0.86 -> V2=0.43 m^3
R, T, m = 287.0, 300.0, 1.0
V1, V2 = 0.86, 0.43
W = m * R * T * np.log(V2 / V1)
print(f"Boundary work = {W/1000:.1f} kJ")  # negative: work done ON the gas
```

**Next:** the other currency - heat - and the first law that ties them together.
