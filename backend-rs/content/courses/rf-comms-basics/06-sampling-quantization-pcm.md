# Sampling, quantization & PCM

To process voice or video with computers we must **digitize** it - three steps:
**sample** in time, **quantize** in amplitude, then **code** into bits (**PCM**,
pulse-code modulation - the format of CDs, telephony, and Wi-Fi voice).

## 1. Sampling and the Nyquist rate

Measure the analog signal at a steady rate $f_s$. The **Nyquist-Shannon theorem**
says you can perfectly reconstruct a signal of bandwidth $B$ if

$$f_s > 2B.$$

Sample too slowly and high frequencies masquerade as low ones - **aliasing**.
Slide the sample rate and watch a slow "alias" appear when $f_s$ drops below
twice the signal frequency:

```plot
{"title": "Aliasing: too few samples create a phantom low frequency (slide fs)", "xLabel": "time", "yLabel": "amplitude", "xRange": [0, 1], "yRange": [-1.3, 1.3], "grid": true, "controls": [{"name": "fs", "range": [3, 40], "value": 9, "label": "sample rate fs"}], "functions": [{"expr": "sin(2*pi*8*x)", "label": "true 8 Hz signal", "color": "#2563eb"}, {"expr": "sin(2*pi*8*(round(x*fs)/fs))", "label": "sampled + held", "color": "#dc2626"}]}
```

That is why an audio CD samples at $44.1$ kHz (above $2 \times 20$ kHz) and you
put an **anti-alias filter** before any sampler.

## 2. Quantization and its noise

Each sample is rounded to one of $L = 2^n$ levels for an $n$-bit code. Rounding
introduces **quantization noise**; the resulting SNR climbs ~$6$ dB per bit:

$$\mathrm{SNR_{dB}} \approx 6.02\,n + 1.76.$$

Slide bit depth and watch the staircase get finer:

```plot
{"title": "Quantization staircase: more bits = finer steps (slide bits)", "xLabel": "time", "yLabel": "amplitude", "xRange": [0, 1], "yRange": [-1.2, 1.2], "grid": true, "controls": [{"name": "bits", "range": [1, 5], "value": 3, "label": "resolution (bits)"}], "functions": [{"expr": "sin(2*pi*x)", "label": "analog", "color": "#94a3b8"}, {"expr": "round(sin(2*pi*x)*pow(2,bits-1))/pow(2,bits-1)", "label": "quantized", "color": "#2563eb"}]}
```

## 3. Coding to bits (PCM)

Map each level to a binary word and you have a bit stream ready for the digital
modulation of the next course.

```mermaid
flowchart LR
  ANALOG["analog in"] --> SH["sample + hold (fs > 2B)"]
  SH --> Q["quantize to 2^n levels"]
  Q --> ENC["encode to bits (PCM)"]
  ENC --> BITS["bit stream"]
```

```matlab
n = 8; L = 2^n;
snr_dB = 6.02*n + 1.76;            % ~50 dB for 8-bit
xq = round(x*(L/2))/(L/2);         % quantize a normalized signal
```

```python
import numpy as np
n = 8; L = 2**n
snr_dB = 6.02*n + 1.76             # ~50 dB for 8-bit
xq = np.round(x*(L/2))/(L/2)       # quantize a normalized signal
```

> **Practical insight:** telephone PCM uses 8 bits at 8 kHz (64 kbit/s) with
> companding so quiet sounds get more levels. CD audio uses 16 bits at 44.1 kHz.
> Bits-per-sample buys SNR; samples-per-second buys bandwidth.

**Next:** the enemy that sets all these limits - noise.
