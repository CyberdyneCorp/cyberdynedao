
# Stress criteria and factor of safety in FEA

FEA returns a full 3D stress tensor at every point, but a single scalar decides
whether ductile metal yields: the **von Mises (distortion-energy) stress**.

$$\sigma_v = \sqrt{\tfrac{1}{2}\big[(\sigma_1-\sigma_2)^2 + (\sigma_2-\sigma_3)^2 + (\sigma_3-\sigma_1)^2\big]}$$

Yielding is predicted when $\sigma_v \ge \sigma_y$, so the local **factor of
safety** is $\text{FoS} = \sigma_y / \sigma_v$. You scan the part for the minimum
FoS and require it to clear the brief (e.g. $\ge 2.0$) across every load case.

```mermaid
flowchart LR
  TEN["Stress tensor at each node"] --> VM["Von Mises sigma_v"]
  VM --> FOS["FoS = sigma_y / sigma_v"]
  FOS --> MIN["Find min FoS over all load cases"]
  MIN --> PASS{"min FoS >= target?"}
  PASS -->|no| REDESIGN["Add material / change problem"]
  PASS -->|yes| ACCEPT["Validated"]
```

```python
import numpy as np

def von_mises(s):  # s = (sxx, syy, szz, sxy, syz, szx) in MPa
    sxx, syy, szz, sxy, syz, szx = s
    return np.sqrt(0.5*((sxx-syy)**2 + (syy-szz)**2 + (szz-sxx)**2)
                   + 3*(sxy**2 + syz**2 + szx**2))

sy = 250.0  # yield stress, MPa
peak = von_mises((180, 60, 0, 40, 0, 0))
print("von Mises:", round(peak, 1), " FoS:", round(sy/peak, 2))
```

Stress concentrations multiply nominal stress by a factor $K_t$ at holes and
fillets; topology optimization's smooth fillets help keep $\sigma_v$ — and thus
FoS — within bounds.

**Next:** check the quantitative methods.
