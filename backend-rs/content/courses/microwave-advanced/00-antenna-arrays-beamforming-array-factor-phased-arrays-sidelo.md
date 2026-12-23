# Antenna arrays & beamforming: array factor, phased arrays & sidelobes

A single antenna has a fixed pattern. Put many of them in an **array** and the
combined pattern is something you can **shape and steer electronically** - the
idea behind every modern radar and 5G base station.

## The array factor

For $N$ identical elements spaced $d$ apart, fed with progressive phase shift
$\beta$, the array's pattern is the single-element pattern times the **array
factor**:

$$AF(\theta) = \sum_{n=0}^{N-1} e^{\,j n(kd\cos\theta + \beta)},
\qquad k = \frac{2\pi}{\lambda}.$$

The elements interfere **constructively** in the direction where the path delay
matches the feed phase. Add more elements and the main beam narrows while
sidelobes appear - slide the element count:

```plot
{"title": "Array factor: more elements -> narrower beam (slide N)", "xLabel": "angle from broadside (degrees)", "yLabel": "|AF| normalized", "xRange": [-90, 90], "yRange": [0, 1.05], "grid": true, "controls": [{"name": "N", "range": [2, 12], "value": 6, "label": "number of elements N"}], "functions": [{"expr": "abs(sin(N*pi/2*sin(rad(x)))/(N*sin(pi/2*sin(rad(x))) + 0.0001))", "label": "|AF| (half-wave spacing)"}]}
```

## Beam steering

Here is the magic: change the **progressive phase** $\beta$ and the beam points in
a new direction with **no moving parts**. The main beam aims where
$kd\cos\theta_0 + \beta = 0$, i.e.

$$\theta_0 = \cos^{-1}\!\left(-\frac{\beta}{kd}\right).$$

A **phased array** sets each element's phase electronically to sweep the beam in
microseconds. Slide the steering phase and watch the beam move:

```plot
{"title": "Phased-array beam steering by progressive phase (slide phase)", "xLabel": "angle (degrees)", "yLabel": "|AF| normalized", "xRange": [-90, 90], "yRange": [0, 1.05], "grid": true, "controls": [{"name": "ph", "range": [-2, 2], "value": 0, "label": "phase shift per element (rad)"}], "functions": [{"expr": "abs(sin(8*(pi/2*sin(rad(x)) + ph/2))/(8*sin(pi/2*sin(rad(x)) + ph/2) + 0.0001))", "label": "|AF|, N=8"}]}
```

## Sidelobes and tapering

Uniform feeding gives the narrowest beam but high (-13 dB) sidelobes. **Amplitude
tapering** (feeding edge elements weaker - Chebyshev, Taylor windows) lowers
sidelobes at the cost of a slightly wider beam - the same window trade-off as in
DSP. **Grating lobes** (false copies of the beam) appear if spacing exceeds
$\lambda/2$, so elements are usually spaced about a half wavelength.

```mermaid
flowchart LR
  SIG["RF signal"] --> SPLIT["split to N elements"]
  SPLIT --> PH["per-element phase shifters"]
  PH --> ANT["N antennas"]
  ANT --> BEAM["steerable combined beam"]
```

## Real applications

- **5G mmWave** base stations use phased arrays to beamform to individual users.
- **AESA radar** (active electronically scanned array) on fighter jets steers
  instantly and tracks many targets.
- **Starlink** user terminals are flat phased arrays that track satellites
  electronically.

```matlab
N = 8; d_over_lambda = 0.5; theta0 = 30;  % steer to 30 deg
k = 2*pi; beta = -k*d_over_lambda*cos(deg2rad(90 - theta0));
% feed element n with phase n*beta
```

```python
import numpy as np
N, d_lam, theta0 = 8, 0.5, np.deg2rad(30)
k = 2*np.pi
beta = -k*d_lam*np.cos(np.pi/2 - theta0)  # progressive phase to steer
phases = np.arange(N)*beta
```

> **Practical insight:** the array factor narrows the beam; the elements' own
> pattern caps how far you can steer before gain falls off (**scan loss**). Real
> arrays combine both, and add taper to tame sidelobes.

**Next:** specialized high-gain antennas - horns, patches, dishes.
