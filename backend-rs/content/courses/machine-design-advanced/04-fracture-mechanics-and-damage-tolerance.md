
# Fracture mechanics and damage tolerance

Real parts contain flaws. **Linear elastic fracture mechanics (LEFM)** describes
the stress field at a crack tip by the **stress intensity factor**:

$$K = Y\,\sigma\sqrt{\pi a},$$

where $a$ is crack length and $Y$ a geometry factor. The crack runs unstably when
$K$ reaches the material's **fracture toughness** $K_{Ic}$, giving the **critical
crack size** $a_c = (K_{Ic}/(Y\sigma))^2/\pi$. **Damage-tolerant design** assumes
a crack exists and ensures it grows slowly and is found before $a_c$.

Sub-critical growth follows **Paris' law**:

$$\frac{da}{dN} = C\,(\Delta K)^m,$$

integrated to predict remaining life from an inspectable flaw to $a_c$.

```python
import numpy as np

C, m = 1.0e-11, 3.0       # Paris constants (mm/cycle, MPa*sqrt(m))
Y = 1.12
dsigma = 120.0            # MPa stress range
a = 0.001                 # m initial crack
da = 1e-6
N = 0.0
Kic = 50.0                # MPa*sqrt(m)
while Y*dsigma*np.sqrt(np.pi*a) < Kic:
    dK = Y*dsigma*np.sqrt(np.pi*a)
    a += C*dK**m*1e-3      # convert mm to m per cycle batch
    N += 1
print(f"cycles to critical crack: {N:.0f}, final a = {a*1e3:.2f} mm")
```

```plot
{"title": "Crack growth da/dN vs delta-K (Paris regime)", "xLabel": "log10(delta K)", "yLabel": "log10(da/dN)", "xRange": [0.5, 2], "yRange": [-9, -4], "grid": true, "functions": [{"expr": "3*x - 11", "label": "log(da/dN) = log C + m log dK", "color": "#16a34a"}]}
```

Inspection intervals are then set so at least two inspections fall between
detectable and critical crack size.

**Next:** putting numbers on safety — reliability-based design.
