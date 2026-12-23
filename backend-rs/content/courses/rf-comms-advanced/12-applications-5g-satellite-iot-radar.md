# Applications: 5G, satellite, IoT & radar

Everything in this track converges in real systems. Here is how the pieces -
modulation, coding, link budgets, antennas, OFDM, SDR - assemble into the radios
that run the modern world.

## 5G cellular: capacity by every means at once

5G stacks **every** trick: **OFDMA** air interface, adaptive **QAM** up to
256-QAM, **LDPC/polar coding** near the Shannon limit, **massive MIMO** and
**beamforming** for spatial reuse, and **millimeter-wave** bands for huge
bandwidth (paying the path-loss price with dense small cells). Three service
classes share it: enhanced mobile broadband, ultra-reliable low-latency comms
(URLLC, for automation), and massive machine-type comms (the IoT below).

## Satellite communications: the link-budget extreme

A geostationary satellite is $\sim 36{,}000$ km away, so path loss is enormous
and the **link budget** rules everything - high-gain dishes, low-noise front-ends,
and heavy **FEC**. **LEO constellations** (Starlink, OneWeb) fly low ($\sim 550$
km) to cut latency and path loss, using **phased arrays** that electronically
track fast-moving satellites. GPS is a satellite link too: **CDMA spread
spectrum** so weak you receive it *below the noise floor*, recovered by
correlation gain.

```plot
{"title": "Why LEO: path loss vs orbit altitude (lower is closer is louder)", "xLabel": "altitude (thousands of km)", "yLabel": "free-space path loss at 12 GHz (dB)", "xRange": [0.5, 36], "yRange": [160, 210], "grid": true, "functions": [{"expr": "20*log10(x*1000) + 20*log10(12000) + 32.45", "label": "FSPL (dB)"}]}
```

## IoT: low power, low rate, long range

Sensors must run years on a coin cell, so IoT radios optimize **energy per bit**,
not speed. **LPWAN** technologies - **LoRa** (chirp spread spectrum), **NB-IoT**,
**Sigfox** - use narrow bandwidth, heavy coding, and tiny duty cycles to reach
kilometers at milliwatts. **Bluetooth Low Energy** and **Zigbee** cover the short
range. The design lever is the link budget run in reverse: minimize transmit
power while still closing the link.

## Radar: communication's sibling

Radar sends a known waveform and listens for the **echo**. Round-trip delay gives
**range** ($d = c\,\tau/2$); the **Doppler shift** gives velocity. It shares the
same DSP, antennas, and phased-array beam steering - **automotive radar** at
77 GHz, **weather radar**, and **air-traffic** radar. The Doppler shift scales
with velocity and carrier frequency:

```plot
{"title": "Radar Doppler shift vs target speed (slide carrier frequency)", "xLabel": "target radial speed (m/s)", "yLabel": "Doppler shift (kHz)", "xRange": [0, 60], "yRange": [0, 35], "grid": true, "controls": [{"name": "fc_GHz", "range": [10, 77], "value": 24, "label": "carrier (GHz)"}], "functions": [{"expr": "2*x*fc_GHz/300", "label": "fd = 2 v fc / c"}]}
```

## The throughline

Information rides a carrier (analog or digital), shaped to fit a bandwidth,
hardened by coding against noise and fading, launched and gathered by antennas,
carried over a budgeted link, and increasingly processed in software. The bands
and standards change; **Shannon, Friis, and the decibel** do not.

```mermaid
flowchart LR
  INFO["information"] --> MOD["modulate + code"]
  MOD --> RF["RF front-end + antenna"]
  RF --> CHAN["channel: loss, noise, fading"]
  CHAN --> RX["antenna + LNA + DSP"]
  RX --> DEMOD["equalize + decode"]
  DEMOD --> OUT["information recovered"]
```

```matlab
c = 3e8; fc = 24e9; v = 30;        % automotive radar
fd = 2*v*fc/c;                     % Doppler shift ~ 4.8 kHz
range = c*1e-6/2;                  % range from 1 us round-trip delay
```

```python
c, fc, v = 3e8, 24e9, 30           # automotive radar
fd = 2*v*fc/c                      # Doppler shift ~ 4.8 kHz
rng_m = c*1e-6/2                   # range from 1 us round-trip delay
```

> **Practical insight:** when you meet any new wireless system, decode it with the
> same checklist - what modulation, what coding, what bandwidth, what antennas,
> what link budget? Every radio is a different balance of the same trade-offs.
