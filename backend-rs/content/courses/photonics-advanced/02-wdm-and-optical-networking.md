# WDM and optical networking

A single coherent channel is powerful; an optical **network** runs dozens of them
on one fiber and switches them across continents - all in the optical domain.

## DWDM: dense channels on a grid

**Dense WDM (DWDM)** packs ~40-96 wavelengths onto one fiber on a standard
frequency grid (e.g. 50 GHz spacing around 1550 nm). Each carries a full coherent
channel, so one fiber moves **tens of terabits per second**. The colors share
amplifiers (EDFAs) and fiber, multiplying capacity without laying new glass.

```plot
{"title": "DWDM channels on the 50 GHz grid (each peak = one wavelength)", "xLabel": "relative frequency (x50 GHz from grid start)", "yLabel": "channel power (norm.)", "xRange": [0, 8], "yRange": [0, 1.2], "grid": true, "functions": [{"expr": "exp(-30*(x-1)^2) + exp(-30*(x-2)^2) + exp(-30*(x-3)^2) + exp(-30*(x-4)^2) + exp(-30*(x-5)^2) + exp(-30*(x-6)^2) + exp(-30*(x-7)^2)", "label": "DWDM comb"}]}
```

## ROADMs: switching colors without electronics

A **reconfigurable optical add-drop multiplexer (ROADM)** lets a node **add**,
**drop**, or **pass through** individual wavelengths under software control,
without converting them to electrical signals. Built from **wavelength-selective
switches**, ROADMs turn point-to-point links into a flexible mesh - operators
re-route a wavelength remotely instead of sending a technician.

```mermaid
flowchart LR
  WEST["west fiber (many colors)"] --> ROADM["ROADM (WSS)"]
  EAST["east fiber (many colors)"] --> ROADM
  ROADM --> THRU["express through-traffic"]
  ROADM --> DROP["drop local wavelengths"]
  ADD["add local wavelengths"] --> ROADM
```

## The optical transport network

Carriers organize all this as the **optical transport network (OTN)**: a layered
hierarchy that wraps client signals (Ethernet, IP) into standardized optical
containers with forward error correction and performance monitoring. The **GMPLS**
control plane and modern SDN controllers provision and protect wavelength paths
end to end.

A channel's reach before it needs regeneration depends on accumulated noise; the
**OSNR** (optical signal-to-noise ratio) degrades as it passes more amplifiers:

```plot
{"title": "OSNR degrades along an amplified DWDM chain (slide span loss)", "xLabel": "number of amplified spans", "yLabel": "OSNR (dB)", "xRange": [1, 40], "yRange": [10, 45], "grid": true, "controls": [{"name": "NF", "range": [4, 8], "value": 5, "label": "amplifier noise figure (dB)"}], "functions": [{"expr": "58 - NF - 10*log10(x) - 16.8", "label": "OSNR after N spans"}]}
```

```matlab
channels = 80; per_ch_Gbps = 400;
capacity_Tbps = channels*per_ch_Gbps/1000;   % 32 Tbps on one fiber
osnr_dB = 58 - 5 - 10*log10(20) - 16.8;       % after 20 spans
```

```python
import numpy as np
channels, per_ch_Gbps = 80, 400
capacity_Tbps = channels*per_ch_Gbps/1000     # 32 Tbps
osnr_dB = 58 - 5 - 10*np.log10(20) - 16.8      # after 20 spans
```

> **Real-world hook:** DWDM + ROADMs are the physical internet backbone and
> cloud-provider inter-data-center links. When you stream a video, your bits ride
> one wavelength through ROADM-switched mesh networks across the country.

**Next:** shrinking all of this onto a chip - integrated photonics.
