# Applications: 5G, Wi-Fi & satellite

Everything in this track shows up, together, in the systems you use daily. The
**same toolbox** -- coding, modulation, OFDM, MIMO -- is retuned for each
environment's constraints.

## 5G NR (cellular)

- **Modulation**: adaptive QPSK up to 256-QAM (1024-QAM on great links).
- **Coding**: **LDPC** for the data channel, **polar** for control.
- **Waveform**: **OFDM** downlink; **DFT-spread OFDM** uplink (lower PAPR to save
  phone battery and amplifier headroom).
- **Antennas**: **massive MIMO** beamforming at the base station; mmWave bands
  for huge bandwidth at short range.

## Wi-Fi (802.11)

- **OFDM** since 802.11a; Wi-Fi 6/6E adds **OFDMA** (subcarrier groups to
  different users), up to 1024-QAM, MU-MIMO, and **LDPC**.
- Operates in unlicensed bands, so it leans on robust coding and retransmission
  (a CRC + ARQ back-channel) rather than raw link margin.

## Satellite and deep space

- **Power-limited**, bandwidth-rich: low-order modulation (QPSK, 8-PSK, APSK) plus
  the **strongest** codes. DVB-S2 uses **LDPC + BCH**; deep-space probes use
  concatenated convolutional + Reed-Solomon, and now LDPC/turbo, squeezing every
  fraction of a dB toward Shannon. The Voyager probes still phone home from
  interstellar space on a handful of watts thanks to coding gain.

```mermaid
flowchart LR
  TB["this track's toolbox"] --> FIVEG["5G: LDPC/polar + OFDM + massive MIMO"]
  TB --> WIFI["Wi-Fi: OFDMA + 1024-QAM + MU-MIMO"]
  TB --> SAT["satellite/deep space: APSK + LDPC/turbo"]
```

## The throughline

Compress to the entropy, protect with a near-capacity code, map to a
constellation as dense as the SNR allows, carry it on OFDM subcarriers to defeat
multipath, and multiply it across antennas with MIMO -- all to push as close to
$C = B\log_2(1 + S/N)$ as physics permits. Different bands, different power
budgets, different standards; one unifying goal. Picking *where* each system sits
on the power-bandwidth plane is the whole game:

```plot
{"title": "Where systems sit on the power-bandwidth plane (illustrative)", "xLabel": "Eb/N0 available (dB)", "yLabel": "spectral efficiency (bits/s/Hz)", "xRange": [-2, 25], "yRange": [0, 11], "grid": true, "points": [{"x": 2, "y": 1, "label": "deep space / IoT", "color": "#16a34a", "size": 8}, {"x": 10, "y": 4, "label": "satellite TV", "color": "#2563eb", "size": 8}, {"x": 22, "y": 10, "label": "5G / Wi-Fi close-in", "color": "#dc2626", "size": 8}], "functions": [{"expr": "log2(1 + pow(10, x/10))", "label": "Shannon limit", "color": "#94a3b8"}]}
```

```matlab
B = 100e6; SNR_dB = 20;       % 5G mid-band, 100 MHz
C = B*log2(1 + 10^(SNR_dB/10));   % ~ 665 Mbit/s ceiling per stream
```

```python
import numpy as np
B, SNR_dB = 100e6, 20
C = B*np.log2(1 + 10**(SNR_dB/10))   # ~ 665 Mbit/s per stream
```

> **Practical insight:** when you read a standard, locate each block from this
> track -- the source codec, the FEC, the constellation, the OFDM numerology, the
> MIMO mode. They are always there, just retuned for the channel.

**Next:** the final check.
