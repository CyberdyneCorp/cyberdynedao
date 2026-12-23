# Aperture & specialized antennas: horn, patch & parabolic

Beyond wire antennas lie the **aperture antennas**, which radiate through a
physical opening. Their gain follows one master rule: bigger electrical aperture =
higher gain.

## The aperture gain law

For an aperture of physical area $A$ and aperture efficiency $e_{ap}$ (typically
0.5-0.7):

$$G = e_{ap}\,\frac{4\pi A}{\lambda^2}.$$

Gain rises with area and with frequency squared. A 1 m dish is mediocre at
1 GHz but spectacular at 30 GHz. Slide aperture diameter and watch gain climb:

```plot
{"title": "Parabolic dish gain vs diameter (slide frequency)", "xLabel": "dish diameter (m)", "yLabel": "gain (dBi)", "xRange": [0.2, 5], "yRange": [10, 60], "grid": true, "controls": [{"name": "fGHz", "range": [1, 40], "value": 12, "label": "frequency (GHz)"}], "functions": [{"expr": "10*log10(0.6*9.8696*x*x*fGHz*fGHz/0.09)", "label": "G ~ 10 log10(eff 4pi A / lambda^2)"}]}
```

## The antenna zoo

| Antenna | Idea | Typical gain | Used in |
|---------|------|--------------|---------|
| **Horn** | flared waveguide | 10-25 dBi | feeds, gain standards |
| **Microstrip / patch** | printed metal patch over ground | 6-9 dBi | phones, GPS, arrays |
| **Parabolic dish** | reflector focuses to a feed | 30-60 dBi | satellite, deep space |
| **Lens / reflectarray** | shapes the wavefront | high | mmWave, imaging |

## The microstrip patch - flat and printable

A **patch** is a metal rectangle about $\lambda/2$ long over a grounded substrate.
It is cheap, flat, and conformal - which is why it dominates phones, GPS, and
array elements. Its bandwidth is narrow (a few percent), traded for size. The
resonant length sets the frequency:

```plot
{"title": "Microstrip patch resonant frequency vs length (slide permittivity)", "xLabel": "patch length (mm)", "yLabel": "resonant frequency (GHz)", "xRange": [5, 60], "yRange": [1, 12], "grid": true, "controls": [{"name": "er", "range": [2, 10], "value": 4.4, "label": "substrate permittivity er"}], "functions": [{"expr": "150/(x*sqrt(er))", "label": "f ~ c/(2 L sqrt(er)), L in mm"}]}
```

## The parabolic dish - the gain champion

A **parabolic reflector** turns a feed's spherical wave into a plane wave (or
focuses an incoming plane wave to the feed). Larger and higher-frequency = a
pencil beam with enormous gain, but it must be pointed precisely and is bulky.

```mermaid
flowchart LR
  FEED["feed horn"] --> DISH["parabolic reflector"]
  DISH --> PLANE["collimated plane wave (pencil beam)"]
```

## Real applications

- **Satellite TV / VSAT**: parabolic dishes, 30-45 dBi.
- **GPS patch antenna** on a phone or car roof.
- **Radio astronomy** dishes and arrays of dishes (interferometers).
- **mmWave imaging and automotive radar** lenses.

```matlab
D = 1.2; lambda = 0.025;           % 1.2 m dish at 12 GHz
A = pi*(D/2)^2; eff = 0.6;
G_dBi = 10*log10(eff*4*pi*A/lambda^2)   % ~41 dBi
```

```python
import numpy as np
D, lam = 1.2, 0.025                # 1.2 m dish at 12 GHz
A, eff = np.pi*(D/2)**2, 0.6
G_dBi = 10*np.log10(eff*4*np.pi*A/lam**2)  # ~41 dBi
```

> **Practical insight:** aperture antennas trade size and pointing accuracy for
> gain. Patches give up gain and bandwidth for being flat and cheap - which is why
> arrays of patches (last lesson) get back the gain while staying conformal.

**Next:** putting energy and intelligence into the signal - active devices.
