
# Gas-power cycles: Otto and Diesel

Internal-combustion engines are modelled with the **air-standard** abstraction:
air as an ideal gas, combustion replaced by heat addition, exhaust by heat
rejection. Two staples:

**Otto cycle** (spark ignition) - heat added at *constant volume*:

$$\eta_{Otto} = 1 - \frac{1}{r^{\,\gamma-1}}, \qquad r = \frac{V_1}{V_2}$$

Efficiency depends only on **compression ratio** $r$ and $\gamma$. Knock limits
gasoline engines to $r \approx 8$-$11$.

**Diesel cycle** (compression ignition) - heat added at *constant pressure*:

$$\eta_{Diesel} = 1 - \frac{1}{r^{\,\gamma-1}}\,\frac{r_c^{\gamma}-1}{\gamma(r_c-1)}$$

with cutoff ratio $r_c = V_3/V_2$. Diesels run higher $r$ ($\approx 14$-$22$), so
despite the cutoff penalty they out-efficiency gasoline engines.

```mermaid
flowchart LR
  A["1: BDC"] -->|isentropic compress| B["2: TDC"]
  B -->|heat in| C["3"]
  C -->|isentropic expand| D["4"]
  D -->|heat reject| A
```

Otto efficiency vs compression ratio:

```plot
{"title": "Air-standard Otto efficiency vs compression ratio", "xLabel": "compression ratio r", "yLabel": "thermal efficiency", "xRange": [4, 16], "yRange": [0.3, 0.7], "grid": true, "functions": [{"expr": "1-1/(x^0.4)", "label": "1 - 1/r^(γ-1), γ=1.4", "color": "#2563eb"}]}
```

```python
import numpy as np
gamma = 1.4
for r in (8, 10, 18):
    eta = 1 - 1/r**(gamma-1)
    print(f"r={r:2d}  eta_Otto={eta:.3f}")
```

**Next:** the gas-turbine cousin - the Brayton cycle.
