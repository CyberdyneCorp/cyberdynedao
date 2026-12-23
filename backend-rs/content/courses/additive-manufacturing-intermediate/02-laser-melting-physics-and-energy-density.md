
# Laser melting physics and energy density

In laser PBF a beam of power $P$ scans at speed $v$, depositing energy into a
moving **melt pool**. Engineers collapse the main parameters into the
**volumetric energy density (VED)**:

$$E_V = \frac{P}{v \, h \, t},$$

where $h$ is hatch spacing and $t$ is layer thickness (units J/mm³). Too low and
the powder under-melts (lack-of-fusion porosity); too high and the pool destabil-
izes into **keyholing** (entrapped vapor pores). A good process window typically
sits around 40-80 J/mm³ for many alloys.

The thermal field around a moving point source follows **Rosenthal's** solution.
For a fast, intense source the **keyhole-mode** threshold scales with the
normalized enthalpy $\Delta H/h_s \propto P/(v\,\sqrt{\cdots})$; in practice we
map porosity vs VED and find a clean valley:

```plot
{"title": "Porosity vs volumetric energy density (process window)", "xLabel": "energy density EV (J/mm^3)", "yLabel": "porosity (%)", "xRange": [20, 120], "yRange": [0, 8], "grid": true, "functions": [{"expr": "0.002*(x-60)^2+0.3", "label": "lack-of-fusion (low) ... keyholing (high)", "color": "#dc2626"}]}
```

A quick VED sweep and the Rosenthal peak temperature in Python:

```python
import numpy as np

def energy_density(P, v, h, t):
    # Volumetric energy density (J/mm^3). P[W], v[mm/s], h,t[mm].
    return P / (v * h * t)

# Sweep laser power for fixed scan strategy
P = np.linspace(150, 400, 6)          # W
v, h, t = 900.0, 0.10, 0.03           # mm/s, mm, mm
print(np.round(energy_density(P, v, h, t), 1))   # -> J/mm^3

# Rosenthal peak temperature rise for a moving point source (quasi-steady)
def rosenthal_dT(P, eta, k, v, r, alpha, T0=300.0):
    # k[W/mm.K], alpha[mm^2/s], r[mm]; on the centreline behind the source
    return (eta * P) / (2 * np.pi * k * r) * np.exp(-v * (r) / (2 * alpha))
```

**Next:** AM materials and the microstructures they form.
