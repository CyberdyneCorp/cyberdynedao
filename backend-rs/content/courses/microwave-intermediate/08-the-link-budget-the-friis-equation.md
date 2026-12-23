# The link budget & the Friis equation

A **link budget** adds up every gain and loss between a transmitter and a
receiver, in dB, to predict the received power - and therefore whether the link
will work. It is the single most useful calculation in wireless engineering.

## Free-space path loss

Even with perfect antennas, power spreads over an ever-larger sphere, so it falls
as $1/r^2$. Expressed as **free-space path loss (FSPL)** in dB:

$$\text{FSPL(dB)} = 20\log_{10} d + 20\log_{10} f + 20\log_{10}\!\frac{4\pi}{c}.$$

Doubling the distance costs **6 dB**; doubling the frequency costs another 6 dB.
Watch path loss climb with distance:

```plot
{"title": "Free-space path loss vs distance (slide frequency)", "xLabel": "distance (km)", "yLabel": "path loss (dB)", "xRange": [0.1, 50], "yRange": [60, 160], "grid": true, "controls": [{"name": "fGHz", "range": [0.5, 30], "value": 2.4, "label": "frequency (GHz)"}], "functions": [{"expr": "20*log10(x) + 20*log10(fGHz) + 92.45", "label": "FSPL (dB), d in km, f in GHz"}]}
```

(The 92.45 constant bundles the units for km and GHz.)

## The Friis transmission equation

Friis ties it all together. In linear form:

$$P_r = P_t\,G_t\,G_r\left(\frac{\lambda}{4\pi d}\right)^2.$$

In **dB** it becomes pure addition - the form engineers actually use:

$$P_r(\text{dBm}) = P_t + G_t + G_r - \text{FSPL}.$$

## EIRP and the full budget

**EIRP** (effective isotropic radiated power) $= P_t + G_t$ is what the antenna
effectively shouts in its best direction (and what regulators cap). A full link
budget chains everything:

$$P_r = \text{EIRP} + G_r - \text{FSPL} - L_{cable} - L_{misc}.$$

Compare $P_r$ to the receiver **sensitivity** (noise floor + required SNR); the
difference is your **link margin**.

```mermaid
flowchart LR
  PT["Pt (TX power)"] --> EIRP["+ Gt = EIRP"]
  EIRP --> LOSS["- FSPL - cable losses"]
  LOSS --> RX["+ Gr = Pr at receiver"]
  RX --> MARGIN["- sensitivity = link margin"]
```

## Real applications

- **GPS**: a ~27 W satellite signal arrives near -130 dBm at your phone - the
  budget shows why you need spreading gain to dig it out of noise.
- **Wi-Fi / 5G cell planning**: how far does coverage reach at a given data rate.
- **Deep-space (e.g. Voyager)**: huge dish gain and ultra-low-noise receivers
  close a link across billions of kilometers.

```matlab
Pt = 20; Gt = 6; Gr = 6;           % dBm, dBi, dBi
fGHz = 2.4; d_km = 1;
FSPL = 20*log10(d_km) + 20*log10(fGHz) + 92.45;  % ~100 dB
Pr = Pt + Gt + Gr - FSPL;          % received power (dBm)
```

```python
import numpy as np
Pt, Gt, Gr = 20, 6, 6              # dBm, dBi, dBi
fGHz, d_km = 2.4, 1
FSPL = 20*np.log10(d_km) + 20*np.log10(fGHz) + 92.45
Pr = Pt + Gt + Gr - FSPL           # dBm
```

> **Practical insight:** because everything is in dB, designing a link is
> bookkeeping: list every plus (powers, antenna gains) and minus (path loss,
> cables, fades) and keep a few dB of **margin** for rain, fading, and aging.

**Next:** plot a radiation pattern and a real link budget yourself.
