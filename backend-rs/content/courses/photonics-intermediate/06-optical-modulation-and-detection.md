# Optical modulation and detection

To send data, you **modulate** the light - vary it in step with the bits - and at
the far end **detect** and decide what was sent.

## Direct vs external modulation

- **Direct modulation:** switch the laser's drive current on and off. Simple and
  cheap, but turning a laser on/off fast smears its wavelength (**chirp**), which
  worsens dispersion - so it is limited to shorter or slower links.
- **External modulation:** run the laser steadily (clean, narrow line) and put a
  separate **modulator** (a Mach-Zehnder or electro-absorption device) in the
  beam to gate it. Low chirp, used for long-haul and high-speed.

## OOK: the simplest scheme

The basic format is **On-Off Keying (OOK)**: light on = 1, light off = 0. The
detector's photocurrent follows the optical power, $I = R \cdot P$, where $R$ is
responsivity. Slide the bit rate and watch a square data pattern get bandwidth-
limited into a rounded signal:

```plot
{"title": "OOK data eye: ideal bits vs bandwidth-limited (slide smoothing)", "xLabel": "time (bit periods)", "yLabel": "optical power (norm.)", "xRange": [0, 8], "yRange": [-0.2, 1.3], "grid": true, "controls": [{"name": "bw", "range": [1, 8], "value": 3, "label": "receiver bandwidth (rel.)"}], "functions": [{"expr": "0.5 + 0.5*sign(sin(pi*x))", "label": "ideal bits", "color": "#94a3b8"}, {"expr": "0.5 + 0.4*sin(pi*x)*bw/(bw+1)", "label": "received (smoothed)", "color": "#2563eb"}]}
```

## Detection and noise

The receiver converts photocurrent to a voltage and compares it to a threshold.
Two fundamental noises blur the decision:

- **Shot noise:** light arrives as discrete photons, so even a steady beam has
  statistical fluctuation - it scales with the square root of the current.
- **Thermal noise:** the receiver's load resistor adds Johnson noise.

The quality metric is the **signal-to-noise ratio** and, for digital links, the
**bit error rate (BER)** and the **eye diagram** - overlay many bits and a clean,
open "eye" means easy decisions. Higher data rates need more received power to
keep the BER low.

```mermaid
flowchart LR
  LASER["CW laser"] --> MZM["Mach-Zehnder modulator"]
  DATA["electrical data"] --> MZM
  MZM --> FIB["fiber"]
  FIB --> PD["photodiode I = R*P"]
  PD --> TIA["transimpedance amp + decision"]
```

```matlab
R = 0.9; Popt = 1e-6;             % A/W, 1 uW received
Iph = R*Popt;                     % photocurrent
q = 1.602e-19; B = 10e9;          % bandwidth 10 GHz
i_shot = sqrt(2*q*Iph*B);         % shot-noise current (rms)
SNR = (Iph/i_shot)^2;
```

```python
import numpy as np
R, Popt = 0.9, 1e-6               # responsivity, received power
Iph = R*Popt                      # photocurrent
q, B = 1.602e-19, 10e9            # charge, bandwidth
i_shot = np.sqrt(2*q*Iph*B)       # shot-noise rms current
SNR = (Iph/i_shot)**2
```

> **Real-world hook:** your home fiber (GPON) uses OOK; 100G+ data-center and
> long-haul links use external modulation and advanced formats (next course).
> The eye diagram on an oscilloscope is how engineers judge a link's health.

**Next:** the passive and active glue of optical systems - components.
