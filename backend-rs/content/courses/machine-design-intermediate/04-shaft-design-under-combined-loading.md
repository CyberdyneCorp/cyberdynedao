
# Shaft design under combined loading

A rotating shaft carrying a steady transverse load sees **fully reversed
bending** (alternating) plus **steady torsion** (mean shear). Combining the
distortion-energy equivalent stresses with the Goodman criterion gives the
**ASME / DE-Goodman** shaft-sizing equation for diameter $d$:

$$\frac{1}{n} = \frac{16}{\pi d^3}\left(\frac{2(K_f M_a)}{S_e}
+ \frac{\sqrt{3}\,(K_{fs} T_m)}{S_{ut}}\right),$$

where $M_a$ is the alternating bending moment, $T_m$ the mean torque, and
$K_f,K_{fs}$ the fatigue stress-concentration factors at the critical section
(usually a shoulder fillet or keyway). Solve for $d$ to size the shaft.

```python
import numpy as np

Ma = 250.0        # N*m alternating bending
Tm = 340.0        # N*m mean torque
Kf, Kfs = 1.7, 1.5
Se, Sut = 210e6, 700e6     # Pa
n = 2.0
term = (16*n/np.pi)*(2*Kf*Ma/Se + np.sqrt(3)*Kfs*Tm/Sut)
d = term**(1/3)
print(f"required shaft diameter d = {d*1e3:.1f} mm")
```

```plot
{"title": "Required diameter vs target factor of safety", "xLabel": "factor of safety n", "yLabel": "diameter d (mm)", "xRange": [1, 4], "yRange": [0, 60], "grid": true, "functions": [{"expr": "30*x^(1/3)", "label": "d ~ n^(1/3)", "color": "#2563eb"}]}
```

After strength, **check deflection and critical speed**: shafts often fail
serviceability (excess slope at bearings, whirl near a natural frequency) before
they fail in fatigue. Standard diameters are then rounded up to stock sizes.

**Next:** the bearings the shaft runs in.
