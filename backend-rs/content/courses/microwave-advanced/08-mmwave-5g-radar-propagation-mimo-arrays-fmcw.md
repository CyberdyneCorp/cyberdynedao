# mmWave, 5G & radar: propagation, MIMO arrays & FMCW

The frontier of microwave engineering is **millimeter wave (mmWave)** - roughly
30-300 GHz - where huge bandwidths enable multi-gigabit links and centimeter-
accurate radar, at the price of brutal propagation.

## mmWave propagation: bandwidth vs reach

Short wavelengths mean tiny antennas (so big arrays fit in a phone) and oceans of
spectrum - but also high path loss, and serious **atmospheric absorption** at
certain bands. Oxygen absorbs hard near **60 GHz**; water vapor peaks elsewhere.
These windows and notches shape which bands are used:

```plot
{"title": "Atmospheric attenuation peaks (oxygen ~60 GHz, water ~22/183 GHz)", "xLabel": "frequency (GHz)", "yLabel": "attenuation (dB/km, schematic)", "xRange": [10, 200], "yRange": [0, 20], "grid": true, "functions": [{"expr": "0.05 + 15*exp(-((x-60)/6)^2) + 2*exp(-((x-22)/3)^2) + 10*exp(-((x-183)/8)^2)", "label": "attenuation (schematic)", "color": "#2563eb"}]}
```

Because path loss is so high, mmWave **leans on phased arrays** (last lessons) to
form high-gain beams that recover the link - 5G mmWave is fundamentally a
beamforming technology.

## Massive MIMO and beamforming

**MIMO** (multiple-input multiple-output) uses many antennas at both ends to send
**parallel data streams** over the same frequency, multiplying capacity. **Massive
MIMO** base stations (dozens to hundreds of elements) form narrow beams per user
(**spatial multiplexing**) - the core capacity trick of 5G. Capacity grows with
the number of spatial streams and SNR (Shannon):

```plot
{"title": "MIMO capacity scales with antenna streams (slide SNR)", "xLabel": "number of spatial streams", "yLabel": "capacity (bits/s/Hz)", "xRange": [1, 16], "yRange": [0, 100], "grid": true, "controls": [{"name": "snr_dB", "range": [0, 30], "value": 15, "label": "SNR per stream (dB)"}], "functions": [{"expr": "x*log2(1 + 10^(snr_dB/10))", "label": "C ~ N log2(1 + SNR)"}]}
```

## FMCW radar: range from frequency

**Frequency-modulated continuous-wave (FMCW)** radar sweeps (chirps) the
transmit frequency linearly. The echo returns delayed, so mixing it with the
current transmit signal yields a **beat frequency** proportional to **range**:

$$f_{beat} = \frac{2 R}{c}\,\frac{B}{T_{chirp}}, \qquad
R = \frac{c\,f_{beat}\,T_{chirp}}{2 B}.$$

A Doppler shift across chirps gives **velocity**. Cheap, robust, and the basis of
automotive radar at 77 GHz.

```mermaid
flowchart LR
  CHIRP["chirp generator"] --> TX["TX antenna"]
  TX --> TGT["target (delay + Doppler)"]
  TGT --> RX["RX antenna"]
  RX --> MIX["mix with TX"]
  MIX --> FFT["FFT -> range & velocity"]
```

## Real applications

- **5G mmWave**: multi-gigabit fixed wireless and dense urban capacity.
- **77 GHz automotive radar**: adaptive cruise, collision avoidance, parking.
- **60 GHz WiGig / gesture radar** (Google Soli) for short-range sensing.
- **mmWave imaging**: airport body scanners.

```matlab
B = 4e9; Tchirp = 40e-6; c = 3e8;  % 4 GHz sweep over 40 us
R = 50;                            % target range (m)
f_beat = 2*R/c * B/Tchirp          % beat frequency -> range
```

```python
import numpy as np
B, Tchirp, c = 4e9, 40e-6, 3e8     # 4 GHz sweep, 40 us chirp
R = 50                             # target range (m)
f_beat = 2*R/c * B/Tchirp          # beat frequency
```

> **Practical insight:** mmWave trades reach for bandwidth and resolution, and pays
> for it with phased-array beamforming. The same array that closes a 5G link also
> steers an automotive radar - the technologies are converging.

**Next:** put a phased array in code and steer the beam.
