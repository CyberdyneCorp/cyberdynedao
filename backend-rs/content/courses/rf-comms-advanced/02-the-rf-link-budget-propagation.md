# The RF link budget & propagation

Will the signal arrive strong enough to decode? A **link budget** answers it by
accounting every gain and loss from transmitter to receiver - in dB, so it is
just addition.

$$P_{rx} = P_{tx} + G_{tx} + G_{rx} - L_{path} - L_{misc}.$$

If $P_{rx}$ exceeds the receiver **sensitivity** (noise floor plus the required
SNR), with margin to spare, the link closes.

## Free-space path loss: the Friis equation

In empty space, power spreads over a sphere, so received power falls as the
**inverse square of distance** and rises with the square of wavelength:

$$P_{rx} = P_{tx}\,G_{tx}\,G_{rx}\left(\frac{\lambda}{4\pi d}\right)^2.$$

In dB the free-space path loss is $\mathrm{FSPL_{dB}} = 20\log_{10} d +
20\log_{10} f + 32.45$ (km, MHz). Slide frequency - higher bands lose more,
which is why millimeter-wave 5G needs dense cells:

```plot
{"title": "Free-space path loss vs distance (slide frequency)", "xLabel": "distance (km)", "yLabel": "path loss (dB)", "xRange": [0.1, 20], "yRange": [60, 140], "grid": true, "controls": [{"name": "fGHz", "range": [0.7, 6], "value": 2, "label": "frequency (GHz)"}], "functions": [{"expr": "20*log10(x) + 20*log10(fGHz*1000) + 32.45", "label": "FSPL (dB)"}]}
```

## Real propagation: it is worse than free space

- **Path-loss exponent:** in cities power falls faster than the square law
  (exponent 3-4) due to obstruction and ground effects.
- **Shadowing:** buildings and terrain block paths (log-normal fades over
  meters).
- **Multipath fading:** reflections arrive with different delays and phases and
  **interfere**. Where they cancel, the signal drops into a deep **fade**. Move a
  half wavelength and it returns - why your phone reception changes when you take
  one step. Slide the reflection delay and watch the fading nulls move:

```plot
{"title": "Multipath fading: direct + reflected paths interfere (slide delay)", "xLabel": "frequency (relative)", "yLabel": "received |H|", "xRange": [0, 10], "yRange": [0, 2.1], "grid": true, "controls": [{"name": "tau", "range": [0.3, 3], "value": 1, "label": "reflection delay"}], "functions": [{"expr": "abs(1 + cos(2*pi*x*tau))", "label": "|1 + reflection|"}]}
```

## Fading types

**Flat fading** dips the whole signal; **frequency-selective fading** dips only
parts of the band (the cause of those nulls above) - which is exactly what OFDM
and equalizers are built to fight.

```matlab
Ptx_dBm = 30; Gtx = 15; Grx = 15; f_MHz = 2000; d_km = 5;
FSPL = 20*log10(d_km) + 20*log10(f_MHz) + 32.45;
Prx_dBm = Ptx_dBm + Gtx + Grx - FSPL;     % received power
```

```python
import numpy as np
Ptx_dBm, Gtx, Grx, f_MHz, d_km = 30, 15, 15, 2000, 5
FSPL = 20*np.log10(d_km) + 20*np.log10(f_MHz) + 32.45
Prx_dBm = Ptx_dBm + Gtx + Grx - FSPL      # received power
```

> **Practical insight:** always design with **margin** (typically 10-20 dB over
> sensitivity) to survive fading, rain, and aging. The link budget is the first
> spreadsheet of any radio system - satellite, cellular, or IoT.

**Next:** the components that supply those gains - antennas and arrays.
