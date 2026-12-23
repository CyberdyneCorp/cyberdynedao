# Channel capacity & the Shannon limit

How fast can you *possibly* send data, error-free, over a noisy channel? In 1948
Claude Shannon answered it exactly - founding information theory. The
**capacity** of a channel of bandwidth $B$ with signal-to-noise ratio SNR is:

$$C = B\,\log_2\!\left(1 + \mathrm{SNR}\right) \quad \text{bits per second}.$$

No code, no modulation, no cleverness can beat $C$. Below it, error-free
communication is possible; above it, impossible. Slide the SNR (in dB) and watch
capacity climb - roughly linearly in dB, since each doubling of SNR adds ~$1$
bit/s/Hz:

```plot
{"title": "Shannon capacity vs SNR (per Hz of bandwidth)", "xLabel": "SNR (dB)", "yLabel": "capacity (bits/s per Hz)", "xRange": [0, 40], "yRange": [0, 14], "grid": true, "controls": [{"name": "B", "range": [1, 5], "value": 1, "label": "bandwidth scale"}], "functions": [{"expr": "B*log2(1 + pow(10, x/10))", "label": "C/B = log2(1 + SNR)"}]}
```

## The two ways to buy bits

Capacity grows **linearly with bandwidth** but only **logarithmically with
power/SNR**. So:

- Doubling bandwidth roughly doubles capacity (cheap, if you have spectrum).
- Doubling power adds only ~$1$ bit/s/Hz (diminishing returns).

This is why 5G chases wide millimeter-wave bandwidth rather than brute power, and
why deep-space links - power-starved but bandwidth-rich - lean on heavy coding.

## Spectral efficiency and the modulation ladder

**Spectral efficiency** (bits/s/Hz) is how close a real system gets to $C/B$.
Each step up the constellation ladder needs more SNR:

```plot
{"title": "SNR needed climbs as you add bits per symbol", "xLabel": "bits per symbol", "yLabel": "approx required SNR (dB)", "xRange": [1, 8], "yRange": [0, 35], "grid": true, "series": [{"points": [[1, 7], [2, 10], [4, 17], [6, 24], [8, 30]], "label": "BPSK to 256-QAM", "color": "#2563eb"}]}
```

```matlab
B = 20e6; snr_dB = 25;
snr = 10^(snr_dB/10);
C = B*log2(1 + snr);               % ~166 Mbit/s in 20 MHz at 25 dB
```

```python
import numpy as np
B, snr_dB = 20e6, 25
snr = 10**(snr_dB/10)
C = B*np.log2(1 + snr)             # ~166 Mbit/s
```

> **Practical insight:** Shannon promises capacity is *reachable* but does not
> say how. Modern **turbo** and **LDPC** codes get within a fraction of a dB of
> the limit - the payoff of the error-control coding lesson.

**Next:** sharing one channel among many users.
