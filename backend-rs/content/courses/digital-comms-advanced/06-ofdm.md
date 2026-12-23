# OFDM

A single wideband carrier suffers badly from frequency-selective fading (ISI).
**OFDM** (Orthogonal Frequency-Division Multiplexing) sidesteps this by sending
many **narrow** subcarriers in parallel -- each so narrow that its own channel
looks **flat**.

## Orthogonal subcarriers via the FFT

The subcarriers are spaced so their peaks land on each other's nulls --
**orthogonal** -- so they overlap in frequency yet do not interfere. The magic:
this exact set of orthogonal tones is computed by an **inverse FFT** at the
transmitter and an **FFT** at the receiver. Cheap silicon does the modulation:

```mermaid
flowchart LR
  BITS["bits"] --> QAM["map to QAM symbols"]
  QAM --> IFFT["IFFT (subcarriers -> time)"]
  IFFT --> CP["add cyclic prefix"]
  CP --> CH["channel"]
  CH --> RCP["remove CP"]
  RCP --> FFT["FFT (time -> subcarriers)"]
  FFT --> EQ["1-tap per-subcarrier equalize"]
```

Three overlapping orthogonal subcarriers -- each peaks where the others are zero:

```plot
{"title": "Orthogonal subcarriers: each peaks at the others' nulls", "xLabel": "frequency (subcarrier spacings)", "yLabel": "subcarrier response", "xRange": [-3, 3], "yRange": [-0.4, 1.1], "grid": true, "functions": [{"expr": "sin(pi*(x+1))/(pi*(x+1) + 0.0001)", "label": "k=-1", "color": "#2563eb"}, {"expr": "sin(pi*x)/(pi*x + 0.0001)", "label": "k=0", "color": "#16a34a"}, {"expr": "sin(pi*(x-1))/(pi*(x-1) + 0.0001)", "label": "k=+1", "color": "#dc2626"}]}
```

## The cyclic prefix: ISI immunity for free

OFDM copies the **end** of each symbol to its front -- the **cyclic prefix
(CP)**. As long as the channel's delay spread is shorter than the CP, multipath
echoes only smear into the disposable prefix, and each subcarrier sees a clean
**single complex multiply** as its channel. Equalization becomes one division per
subcarrier -- the per-subcarrier equalizer mentioned in the Intermediate course.

## PAPR: the catch

Summing many subcarriers occasionally lines them all up, producing a large
**peak-to-average power ratio (PAPR)**. That stresses the power amplifier (which
must stay linear up to the peaks, hurting efficiency). Slide the number of
subcarriers and watch the worst-case PAPR grow:

```plot
{"title": "OFDM worst-case PAPR grows with subcarrier count N", "xLabel": "number of subcarriers N", "yLabel": "peak/average power (dB)", "xRange": [4, 256], "yRange": [0, 25], "grid": true, "controls": [{"name": "scale", "range": [0.5, 1.5], "value": 1, "label": "PAPR back-off factor"}], "functions": [{"expr": "scale*10*log10(x)", "label": "PAPR ~ 10 log10(N)"}]}
```

```matlab
N = 64; cp = 16;
x = ifft(X, N);              % subcarrier symbols X -> time
xcp = [x(end-cp+1:end) x];   % prepend cyclic prefix
```

```python
import numpy as np
N, cp = 64, 16
x = np.fft.ifft(X)                 # X = subcarrier symbols
xcp = np.concatenate([x[-cp:], x]) # prepend cyclic prefix
```

> **Practical insight:** OFDM is the backbone of Wi-Fi (since 802.11a), 4G LTE,
> 5G NR downlink, DVB, and DSL. PAPR is its Achilles heel -- 5G uplink offers a
> lower-PAPR variant (DFT-spread OFDM) to spare phone battery and amplifier.

**Next:** using many antennas at once -- MIMO.
