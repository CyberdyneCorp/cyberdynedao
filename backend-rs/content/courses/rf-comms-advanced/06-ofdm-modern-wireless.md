# OFDM & modern wireless

Frequency-selective fading punches nulls into a wideband signal, and high symbol
rates cause severe ISI. **OFDM** (orthogonal frequency-division multiplexing)
sidesteps both by splitting one fast data stream across **many slow, narrow
subcarriers** carried in parallel.

## Why it works

Each subcarrier is narrow enough that the channel looks **flat** across it - so a
deep fade kills only a few subcarriers (recovered by coding) instead of
corrupting everything. The subcarriers are **orthogonal**: spaced exactly so each
one's spectrum is zero at every other's center, letting them overlap without
interfering. The whole symbol is generated with one **IFFT** and recovered with
one **FFT** - cheap in silicon.

```plot
{"title": "OFDM subcarriers: orthogonal sincs overlap but do not interfere", "xLabel": "frequency (subcarrier spacings)", "yLabel": "amplitude", "xRange": [-3, 3], "yRange": [-0.4, 1.1], "grid": true, "functions": [{"expr": "sin(pi*(x))/(pi*(x) + (x==0))", "label": "subcarrier 0", "color": "#2563eb"}, {"expr": "sin(pi*(x-1))/(pi*(x-1) + ((x-1)==0))", "label": "subcarrier +1", "color": "#dc2626"}, {"expr": "sin(pi*(x+1))/(pi*(x+1) + ((x+1)==0))", "label": "subcarrier -1", "color": "#16a34a"}]}
```

## The cyclic prefix: killing ISI between symbols

OFDM copies the tail of each symbol to its front - the **cyclic prefix (CP)**. As
long as the channel's delay spread is shorter than the CP, the multipath echoes
of the previous symbol decay within the prefix and the FFT window sees a clean,
periodic symbol. The CP costs a little overhead to make the channel a simple
per-subcarrier multiply.

```mermaid
flowchart LR
  BITS["bits"] --> QAM["map to QAM per subcarrier"]
  QAM --> IFFT["IFFT: build time symbol"]
  IFFT --> CP["add cyclic prefix"]
  CP --> CHAN["multipath channel"]
  CHAN --> RMCP["remove CP"]
  RMCP --> FFT["FFT: recover subcarriers"]
  FFT --> EQ["1-tap equalize per subcarrier"]
```

## Where it runs the world

OFDM (and its multi-user form **OFDMA**) is the air interface of **Wi-Fi
(802.11a/g/n/ac/ax)**, **LTE**, **5G NR**, **DVB** digital TV, and **DSL**.
Numbers vary - LTE uses $15$ kHz subcarrier spacing; 5G scales it ($15$ to $240$
kHz) to trade latency against robustness.

## The catch

OFDM's sum of many subcarriers can momentarily peak high - a high
**peak-to-average power ratio (PAPR)** that stresses the power amplifier. It is
also sensitive to frequency offset and phase noise, which break orthogonality.

```matlab
Nsc = 64; cp = 16;
data = (2*randi([0 1],1,Nsc)-1) + 1j*(2*randi([0 1],1,Nsc)-1);
sym = ifft(data);                  % time-domain OFDM symbol
tx = [sym(end-cp+1:end) sym];      % prepend cyclic prefix
```

```python
import numpy as np
rng = np.random.default_rng(0)
Nsc, cp = 64, 16
data = (2*rng.integers(0,2,Nsc)-1) + 1j*(2*rng.integers(0,2,Nsc)-1)
sym = np.fft.ifft(data)            # time-domain OFDM symbol
tx = np.concatenate([sym[-cp:], sym])  # prepend cyclic prefix
```

> **Practical insight:** OFDM turns a nasty multipath channel into a bank of easy
> flat channels you equalize with one complex multiply each. That simplicity is
> why it won - despite the PAPR headache.

**Next:** doing all of this in software - SDR and DSP.
