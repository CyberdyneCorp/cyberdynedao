
# Tolerances and process capability

A drawing specifies a nominal dimension with a **tolerance**; the process must
hold it. The link between a process's natural spread and the tolerance band is
the **capability index**. For a centered process,

$$C_p = \frac{\text{USL} - \text{LSL}}{6\sigma}, \qquad
C_{pk} = \min\!\left(\frac{\text{USL}-\mu}{3\sigma},\ \frac{\mu-\text{LSL}}{3\sigma}\right)$$

$C_p$ compares tolerance width to six standard deviations; $C_{pk}$ penalises a
shifted mean. $C_{pk} \ge 1.33$ is a common target (about 30 ppm defects).

```python
import numpy as np

USL, LSL = 10.05, 9.95          # mm spec limits
mu, sigma = 10.01, 0.012        # measured mean and std (mm)
Cp  = (USL - LSL) / (6 * sigma)
Cpk = min((USL - mu) / (3 * sigma), (mu - LSL) / (3 * sigma))
print(f"Cp = {Cp:.2f}, Cpk = {Cpk:.2f}")
# expected fraction out of spec (normal model)
from math import erf, sqrt
def tail(z): return 0.5 * (1 - erf(z / sqrt(2)))
ppm = 1e6 * (tail((USL - mu)/sigma) + tail((mu - LSL)/sigma))
print(f"expected defects ~ {ppm:.0f} ppm")
```

```plot
{"title": "Process distribution inside the tolerance band", "xLabel": "deviation from mean (in sigma)", "yLabel": "probability density", "xRange": [-4, 4], "yRange": [0, 0.45], "grid": true, "functions": [{"expr": "exp(-x^2/2)/sqrt(2*3.14159)", "label": "process spread", "color": "#2563eb"}]}
```

Tighter tolerances need either a more capable (lower $\sigma$) process or a
costlier finishing step, so tolerances should be no tighter than the function
requires.

**Next:** test what you've learned.
