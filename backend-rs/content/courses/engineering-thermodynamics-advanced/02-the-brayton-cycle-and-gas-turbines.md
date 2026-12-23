
# The Brayton cycle and gas turbines

The **Brayton cycle** powers jet engines and combined-cycle plants: compress air,
burn fuel at constant pressure, expand through a turbine. Air-standard, the ideal
efficiency depends only on the **pressure ratio** $r_p = p_2/p_1$:

$$\eta_{Brayton} = 1 - \frac{1}{r_p^{\,(\gamma-1)/\gamma}}$$

```mermaid
flowchart LR
  IN[air in] --> C[Compressor]
  C --> CC[Combustor, Qin]
  CC --> T[Turbine]
  T --> OUT[exhaust, Qout]
  T -.->|shaft| C
```

But efficiency is not the whole story: **net specific work** has an optimum
pressure ratio, peaking near $r_{p,opt} = (T_3/T_1)^{\gamma/[2(\gamma-1)]}$. Push
$r_p$ too high and the compressor eats the turbine's output. **Real** machines
add component efficiencies, and the **back-work ratio** (compressor work / turbine
work) is large (~40-60%), so isentropic efficiencies dominate performance.

Efficiency vs pressure ratio:

```plot
{"title": "Ideal Brayton efficiency vs pressure ratio", "xLabel": "pressure ratio rp", "yLabel": "thermal efficiency", "xRange": [2, 40], "yRange": [0.2, 0.7], "grid": true, "functions": [{"expr": "1-1/(x^0.2857)", "label": "1 - rp^-(γ-1)/γ", "color": "#16a34a"}]}
```

Regeneration, intercooling and reheat plus a Rankine bottoming cycle push
**combined-cycle** plants past 60% - the highest of any heat engine.

```python
import numpy as np
gamma = 1.4
T1, T3 = 300.0, 1500.0
rp = np.linspace(2, 40, 400)
eta = 1 - rp**(-(gamma-1)/gamma)
# net-work-optimal pressure ratio
rp_opt = (T3/T1)**(gamma/(2*(gamma-1)))
print(f"rp for max net work ~ {rp_opt:.1f}")
```

**Next:** run the cycles backwards - refrigeration and heat pumps.
