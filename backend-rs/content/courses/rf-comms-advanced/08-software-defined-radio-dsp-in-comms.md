# Software-defined radio & DSP in comms

For most of radio history, each function lived in dedicated analog hardware.
**Software-defined radio (SDR)** moves the boundary: digitize as close to the
antenna as possible, then do filtering, mixing, modulation, and demodulation in
**software/DSP**. Change the waveform by changing code, not soldering.

```mermaid
flowchart LR
  ANT["antenna"] --> RF["minimal RF: amplify + filter"]
  RF --> ADC["wideband ADC"]
  ADC --> DSP["DSP / FPGA / CPU: all the rest in software"]
  DSP --> DAC["DAC (transmit)"]
  DAC --> RFTX["RF out"]
```

## The I/Q sample stream

An SDR delivers a stream of complex **I/Q samples** - the same in-phase/quadrature
representation from the front-end lesson. In this form every operation is DSP:

- **Mixing** = multiply by a complex exponential $e^{j 2\pi f t}$.
- **Filtering** = convolve with FIR/IIR taps.
- **Demodulation** = geometry on I/Q (phase angle for FM, nearest constellation
  point for QAM).

Multiplying a complex sample by $e^{j\theta}$ **rotates** it - a tunable digital
mixer. Press Play to watch a sample rotate around the I/Q plane as the digital
LO advances:

```plot
{"title": "Digital downconversion: multiply by e^(j*theta) rotates the sample", "xLabel": "I", "yLabel": "Q", "xRange": [-1.3, 1.3], "yRange": [-1.3, 1.3], "grid": true, "animate": {"param": "t", "range": [0, 6.2832], "label": "LO phase"}, "parametric": [{"x": "cos(t)", "y": "sin(t)", "range": [0, 6.2832], "label": "unit circle", "color": "#94a3b8"}], "points": [{"xExpr": "cos(t)", "yExpr": "sin(t)", "label": "rotating sample", "color": "#dc2626", "size": 7, "trail": true}]}
```

## The decimation / interpolation trick

A wideband ADC produces a torrent of samples. DSP **filters then decimates**
(keeps every $M$-th sample) to focus on the channel of interest at a manageable
rate - and **interpolates** on transmit. This polyphase resampling is the
bread-and-butter of any SDR receiver.

## Why it matters

- **One radio, many standards:** the same hardware runs FM, ADS-B, LTE, or your
  own protocol by loading software.
- **Rapid prototyping & research:** test a new waveform in an afternoon.
- **The ecosystem:** **GNU Radio**, **RTL-SDR** dongles, and **USRP** boards, with
  DSP in Python (`numpy`, `scipy.signal`) and C++.

```matlab
fs = 1e6; t = (0:fs-1)/fs;
iq = exp(1j*2*pi*1e5*t);           % a complex tone at 100 kHz
lo = exp(-1j*2*pi*1e5*t);
baseband = iq.*lo;                 % digital downconversion to DC
```

```python
import numpy as np
fs = 1_000_000
t = np.arange(fs)/fs
iq = np.exp(1j*2*np.pi*1e5*t)      # complex tone at 100 kHz
lo = np.exp(-1j*2*np.pi*1e5*t)
baseband = iq*lo                   # digital downconversion to DC
```

> **Practical insight:** SDR pushes the analog/digital line ever closer to the
> antenna as ADCs get faster. The skills that matter become **DSP and software**
> - the same numpy you use in these labs is the language of modern radio.

**Next:** put a link budget and an OFDM symbol together in code.
