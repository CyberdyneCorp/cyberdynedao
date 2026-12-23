# Antennas: the dipole, gain & radiation patterns

An **antenna** is a matched transition between a guided wave (on a line) and a
free-space wave. When current oscillates in a conductor comparable to a
wavelength, it **radiates**.

## The half-wave dipole

The classic antenna is a conductor a **half wavelength** long, fed in the middle.
At resonance it presents ~73 ohms (close to 50 ohm cable) and radiates a
doughnut-shaped pattern - strongest broadside, nothing off the ends. Its
normalized pattern:

```plot
{"title": "Half-wave dipole radiation pattern (relative field vs angle)", "xLabel": "angle from antenna axis (deg)", "yLabel": "relative field", "xRange": [0, 180], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "abs(cos(1.5708*cos(rad(x)))/sin(rad(x) + 0.0001))", "label": "dipole pattern"}]}
```

Note the deep nulls at 0 and 180 degrees (off the ends) and the broad maximum at
90 degrees (broadside).

## Gain, directivity & beamwidth

- **Directivity** $D$ - how much a pattern concentrates power versus an
  isotropic radiator.
- **Gain** $G = e\,D$ - directivity times efficiency $e$, usually in **dBi**.
- **Beamwidth** - the angular width of the main lobe.

A bigger antenna (in wavelengths) makes a **narrower, higher-gain** beam. Slide
an aperture size and watch the beam sharpen and the peak rise:

```plot
{"title": "Bigger aperture = narrower, higher-gain beam (slide size)", "xLabel": "angle (deg)", "yLabel": "relative field", "xRange": [-60, 60], "yRange": [0, 1.05], "grid": true, "controls": [{"name": "D", "range": [1, 8], "value": 3, "label": "aperture size (wavelengths)"}], "functions": [{"expr": "abs(sin(D*rad(x)*3.1416 + 0.0001)/(D*rad(x)*3.1416 + 0.0001))", "label": "array-factor beam"}]}
```

## Near field vs far field

Close to the antenna (the **near field**, within ~$2D^2/\lambda$) the fields are
complicated and store reactive energy. Far away (the **far field**) the wave is
a clean spherical wave and the pattern is fixed - this is where you measure and
use an antenna.

## The Friis transmission equation

How much power reaches a receiver in free space:

$$\frac{P_r}{P_t} = G_t\,G_r\left(\frac{\lambda}{4\pi R}\right)^2.$$

The $1/R^2$ free-space spreading (and the $\lambda^2$) is why links get weaker
with distance and higher frequency. Slide the gain product:

```plot
{"title": "Friis: received power vs range (slide combined antenna gain)", "xLabel": "range R (km)", "yLabel": "relative received power", "xRange": [1, 20], "yRange": [0, 1.05], "grid": true, "controls": [{"name": "G", "range": [1, 10], "value": 4, "label": "Gt*Gr (linear)"}], "functions": [{"expr": "G/(x^2)", "label": "Pr ~ G / R^2"}]}
```

```mermaid
flowchart LR
  TX["transmitter Pt, gain Gt"] --> PATH["free space, range R, loss ~ R^2"]
  PATH --> RX["receiver Pr, gain Gr"]
```

## Where this shows up

Antenna types match the job: **dipole/monopole** (broadcast, FM), **Yagi** (TV,
ham), **patch** (GPS, phones), **parabolic dish** (satellite, radio astronomy),
and **phased arrays** (radar, 5G beamforming - steering the beam electronically).

```matlab
lambda = 0.125; R = 1000; Gt = 2; Gr = 2;
Pr_over_Pt = Gt*Gr*(lambda/(4*pi*R))^2;   % Friis free-space ratio
```

```python
import numpy as np
lam, R, Gt, Gr = 0.125, 1000, 2, 2
ratio = Gt*Gr*(lam/(4*np.pi*R))**2        # Friis ratio
```

**Next:** guiding microwaves without radiating - waveguides.
