
# Fatigue of welded joints

Welds are the Achilles' heel of fabricated structures: the weld toe is a sharp
notch full of residual tensile stress and defects, so fatigue cracks start there
regardless of base-metal strength. Codes (IIW, Eurocode 3, AWS) classify each
detail into a **FAT class** — the stress range (MPa) giving $2\times10^6$ cycles —
and apply a common S-N slope ($m=3$):

$$N = \frac{C}{(\Delta\sigma)^m}, \qquad \Delta\sigma_{FAT}=\text{class at }2\times10^6.$$

The modern approach is the **structural hot-spot stress**: extrapolate the
geometric stress to the weld toe (ignoring the singular notch peak), then enter a
single hot-spot S-N curve. The **effective notch stress** method ($r=1$ mm
fictitious radius) goes further for local FEA.

```python
import numpy as np

# Eurocode 3 detail category C = FAT 90 (MPa) at 2e6, slope m = 3
FAT = 90.0
m = 3.0
C = FAT**m * 2e6                 # S-N constant
for dS in (60.0, 90.0, 140.0):
    N = C/dS**m
    print(f"stress range {dS:.0f} MPa -> life {N:.2e} cycles")
```

```plot
{"title": "Weld S-N curve (FAT 90, slope m=3)", "xLabel": "log10(cycles N)", "yLabel": "stress range (MPa)", "xRange": [4, 8], "yRange": [40, 300], "grid": true, "functions": [{"expr": "10^((log(2e6*90^3)/log(10) - x)/3)", "label": "log dS = (log C - log N)/3", "color": "#dc2626"}]}
```

Life is improved by **post-weld treatments** (toe grinding, TIG dressing, HFMI
peening) that blunt the notch and add compressive residual stress.

**Next:** designing with cracks present — fracture mechanics.
