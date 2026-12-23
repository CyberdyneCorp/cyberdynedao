
# Metals & alloy design

Engineering metals are rarely pure — they are **alloys** designed by combining the
strengthening mechanisms from the Intermediate course against cost, weight,
corrosion and formability targets.

- **Steels** — Fe-C plus alloying (Cr, Ni, Mo, V). Stainless steels use ≥ 10.5 %
  Cr for a passive $\mathrm{Cr_2O_3}$ film; HSLA steels use micro-alloying +
  grain refinement.
- **Aluminium alloys** — light ($\rho \approx 2.7$ g/cm³), age-hardened (2xxx,
  7xxx) for aerospace.
- **Titanium** — high specific strength, biocompatible, expensive.
- **Superalloys** — Ni-based, $\gamma'$-strengthened for turbine creep
  resistance.

The figure of merit for lightweighting is **specific strength** $\sigma_y/\rho$.
Plotting it shows why Ti and CFRP displace steel where mass matters even at higher
cost:

```plot
{"title": "Specific strength vs density (lightweighting target)", "xLabel": "density rho (g/cm^3)", "yLabel": "specific strength sigma_y/rho (rel.)", "xRange": [1, 9], "yRange": [0, 200], "grid": true, "functions": [{"expr": "400/x", "label": "constant strength contour (sigma_y/rho)", "color": "#16a34a"}]}
```

A first-pass alloy screen ranking candidates by specific strength:

```python
import numpy as np
alloys = ["mild steel", "7075-Al", "Ti-6Al-4V", "Mg AZ31"]
sy     = np.array([250., 500., 900., 200.])    # MPa
rho    = np.array([7.85, 2.81, 4.43, 1.77])    # g/cm^3
spec   = sy / rho
for a, s in sorted(zip(alloys, spec), key=lambda p: -p[1]):
    print(f"{a:12s}  specific strength = {s:6.1f} MPa/(g/cm^3)")
```

Modern practice couples thermodynamic (CALPHAD) databases with these targets to
design alloys computationally — covered in the final lesson.

**Next:** the hard, brittle, heat-resistant class — ceramics and glasses.
