# Antennas & arrays for comms

The **antenna** converts guided waves to radiated ones and back. Its key spec for
a link budget is **gain** - not amplification, but how it *concentrates* power in
a direction relative to an isotropic radiator (dBi).

## Radiation pattern, gain, and directivity

A dipole radiates a doughnut; a dish or array focuses a narrow beam. More gain
means a narrower **beamwidth** and longer reach in that direction. **Effective
aperture** links gain to physical size: bigger (in wavelengths) = more gain.

## The phased array: steer the beam electronically

Feed an array of elements with progressive **phase shifts** and the wavefronts
add up in a chosen direction - **beam steering** with no moving parts. The array
factor for $N$ elements spaced $d$ with phase step controlled by steering angle
sharpens as $N$ grows. Slide the number of elements and watch the main beam
narrow:

```plot
{"title": "Phased-array pattern: more elements = narrower beam (slide N)", "xLabel": "angle (radians from broadside)", "yLabel": "normalized array factor", "xRange": [-1.5, 1.5], "yRange": [0, 1.1], "grid": true, "controls": [{"name": "N", "range": [2, 12], "value": 6, "label": "number of elements"}], "functions": [{"expr": "abs(sin(N*pi*sin(x)/2)/(N*sin(pi*sin(x)/2) + (x==0)*0.0001))", "label": "array factor"}]}
```

Steering electronically (a slider on the *phase*) sweeps that beam across the sky
- the basis of 5G base stations, radar, and satellite ground terminals:

```plot
{"title": "Beam steering: a phase ramp points the beam (slide steer angle)", "xLabel": "angle (radians)", "yLabel": "array factor", "xRange": [-1.5, 1.5], "yRange": [0, 1.1], "grid": true, "controls": [{"name": "s", "range": [-1, 1], "value": 0, "label": "steer angle (rad)"}], "functions": [{"expr": "abs(sin(8*pi*(sin(x)-sin(s))/2)/(8*sin(pi*(sin(x)-sin(s))/2) + ((x-s)==0)*0.0001))", "label": "steered beam (N=8)"}]}
```

## MIMO: many antennas, more capacity

**MIMO** (multiple-input multiple-output) uses several antennas at both ends.
Multipath - usually the enemy - becomes an asset: independent paths form parallel
**spatial streams**, multiplying capacity *without more bandwidth or power*.

```mermaid
flowchart LR
  TX1["Tx antenna 1"] --> CH["rich scattering channel"]
  TX2["Tx antenna 2"] --> CH
  CH --> RX1["Rx antenna 1"]
  CH --> RX2["Rx antenna 2"]
  RX1 --> EQ["MIMO decoder: separate streams"]
  RX2 --> EQ
```

- **Spatial multiplexing:** send different data on each stream (more throughput).
- **Diversity:** send the same data on each path (more reliability).
- **Beamforming:** shape the combined pattern toward a user (more range/SNR).
- **Massive MIMO** (5G): dozens-to-hundreds of elements serve many users at once.

```matlab
N = 8; d = 0.5;                    % elements, spacing in wavelengths
theta = linspace(-pi/2, pi/2, 400);
AF = abs(sin(N*pi*d*sin(theta)) ./ (N*sin(pi*d*sin(theta)) + eps));
```

```python
import numpy as np
N, d = 8, 0.5
theta = np.linspace(-np.pi/2, np.pi/2, 400)
AF = np.abs(np.sin(N*np.pi*d*np.sin(theta))
            / (N*np.sin(np.pi*d*np.sin(theta)) + 1e-9))
```

> **Practical insight:** antenna gain is cheaper than transmit power and adds at
> *both* ends of a link. Phased arrays and MIMO are why 5G and Wi-Fi keep scaling
> capacity in fixed spectrum.

**Next:** the modulation that beats fading - OFDM.
