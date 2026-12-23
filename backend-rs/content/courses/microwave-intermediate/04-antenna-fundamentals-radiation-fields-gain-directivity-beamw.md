# Antenna fundamentals: radiation, fields, gain, directivity & beamwidth

An **antenna** is a transducer between a guided wave (on a line) and a radiated
wave (in free space). Accelerating charges radiate; an antenna is just a
structure shaped to do that efficiently in the directions you want.

## Near field and far field

Close to the antenna (the **near field**, reactive zone) energy sloshes back and
forth without radiating. Beyond roughly the **Fraunhofer distance**

$$d_{far} = \frac{2 D^2}{\lambda}$$

(with $D$ the largest antenna dimension) you are in the **far field**, where the
pattern stops changing shape and the wave looks locally planar. Antenna specs and
range measurements assume the far field.

## Directivity, gain and efficiency

- **Directivity** $D$: how concentrated the radiation is compared to an
  isotropic (equal-in-all-directions) radiator.
- **Gain** $G = e_{rad}\,D$: directivity reduced by **radiation efficiency**
  $e_{rad}$ (ohmic and mismatch losses). Usually quoted in **dBi** (dB over
  isotropic).
- A useful approximation links gain to the beam solid angle:
  $G \approx \dfrac{4\pi}{\theta_E\,\theta_H}$ (beamwidths in radians).

So a **narrower beam means higher gain** - you trade coverage for reach. Slide the
beamwidth and watch the peak gain climb:

```plot
{"title": "Narrower beam -> higher gain (slide beamwidth)", "xLabel": "beamwidth (degrees)", "yLabel": "approx gain (dBi)", "xRange": [2, 120], "yRange": [0, 45], "grid": true, "controls": [{"name": "k", "range": [25000, 41000], "value": 32400, "label": "aperture constant"}], "functions": [{"expr": "10*log10(k/(x*x))", "label": "G ~ 10 log10(k / BW^2)"}]}
```

## The radiation pattern and beamwidth

The **radiation pattern** is gain vs direction. Key features: the **main lobe**
(the beam), the **half-power beamwidth (HPBW)** where it drops 3 dB, and the
**sidelobes** (unwanted minor lobes). A normalized power pattern of a typical
beam:

```plot
{"title": "Antenna power pattern: main lobe, 3 dB beamwidth & sidelobes", "xLabel": "angle (degrees)", "yLabel": "normalized power (dB)", "xRange": [-90, 90], "yRange": [-40, 2], "grid": true, "functions": [{"expr": "10*log10(max(0.0001, (sin(rad(x)*4)/(rad(x)*4 + 0.0001))^2))", "label": "pattern (dB)", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  TX["transmit chain"] --> ANT["antenna"]
  ANT --> NF["near field (reactive)"]
  NF --> FF["far field (radiating, pattern fixed)"]
```

## Real applications

- A **dish antenna** for satellite TV has high gain (narrow beam) so it must be
  pointed precisely.
- A **base station sector antenna** is shaped to flood a 120 degree wedge of
  cells.
- **Sidelobe control** matters in radar (to reject clutter and jamming).

```matlab
D = 0.5; lambda = 0.06;            % 0.5 m dish at 5 GHz
d_far = 2*D^2/lambda               % far-field distance ~ 8.3 m
G_dBi = 10*log10(32400/(10*10));   % ~25 dBi for a 10 deg x 10 deg beam
```

```python
import numpy as np
D, lam = 0.5, 0.06                 # 0.5 m dish at 5 GHz
d_far = 2*D**2/lam                 # ~8.3 m
G_dBi = 10*np.log10(32400/(10*10)) # ~25 dBi for a 10x10 deg beam
```

> **Practical insight:** gain, beamwidth, and aperture size are three views of one
> thing. Bigger aperture (in wavelengths) = narrower beam = higher gain. You
> cannot have an omnidirectional high-gain antenna.

**Next:** the simplest real antennas - the dipole and monopole.
