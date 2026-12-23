# Performance over channels

Picking a modulation is choosing a point in a tradeoff space. Two axes matter:
**how reliable** (BER vs SNR) and **how efficient** (bits/s/Hz).

## BER vs SNR: the waterfall curves

Plot BER against $E_b/N_0$ and every scheme makes a **waterfall**: nearly flat,
then a cliff. Denser constellations (higher-order QAM) need **more** $E_b/N_0$ to
hit the same BER, because their points sit closer together. Slide $E_b/N_0$ and
compare BPSK/QPSK against a denser scheme (illustrative exponential approxima-
tions for in-browser plotting):

```plot
{"title": "BER waterfalls: dense schemes need more Eb/N0 (approx)", "xLabel": "Eb/N0 (linear)", "yLabel": "BER (approx)", "xRange": [1, 15], "yRange": [0, 0.4], "grid": true, "controls": [{"name": "shift", "range": [0, 6], "value": 3, "label": "extra Eb/N0 needed by 16-QAM"}], "functions": [{"expr": "0.5*exp(-x)", "label": "BPSK/QPSK (approx)", "color": "#2563eb"}, {"expr": "0.5*exp(-x/(1 + shift))", "label": "16-QAM (approx, shifted)", "color": "#dc2626"}]}
```

## Bandwidth efficiency and the power-bandwidth tradeoff

Bandwidth efficiency is $\eta = \log_2 M$ bits/s/Hz (before pulse-shaping
overhead). You can buy more bits/s/Hz (denser modulation) **or** more robustness
(spread spectrum, lower order), but not both for free -- spend **power** to get
bandwidth back, or spend **bandwidth** to get power back:

| Regime | Strategy | Example |
|--------|----------|---------|
| **Power-limited** (deep space, IoT) | low-order modulation + heavy coding | Voyager, LoRa, NB-IoT |
| **Bandwidth-limited** (urban cellular, cable) | high-order QAM | 5G mid-band, DOCSIS |

```mermaid
flowchart LR
  P["more power / Eb/N0"] --> R["robust link"]
  BW["more bandwidth"] --> R
  R --> CAP["target throughput at target BER"]
```

```matlab
M = [2 4 16 64 256];
eta = log2(M);               % 1 2 4 6 8 bits/s/Hz
```

```python
import numpy as np
M = np.array([2, 4, 16, 64, 256])
eta = np.log2(M)             # 1 2 4 6 8 bits/s/Hz
```

> **Practical insight:** deep-space probes are power-limited (tiny received
> power, unlimited bandwidth) so they use low-order modulation + powerful codes;
> a cable modem is bandwidth-limited so it cranks QAM as high as the SNR allows.

**Next:** the theoretical ceiling on all of this -- information theory.
