# PCM & the analog-to-digital bridge

PAM samples still take *continuous* heights. **Pulse-code modulation (PCM)**
finishes the job by **quantizing** each sample to one of $L = 2^n$ levels and
encoding that level as an $n$-bit codeword — the complete analog-to-digital
conversion behind CDs, digital telephony and everything downstream:

```mermaid
flowchart LR
  PAM["sampled values"] --> QNT["quantize to L = 2^n levels"]
  QNT --> ENC["encode to n-bit codewords"]
  ENC --> BITS["PCM bit stream"]
```

Quantizing introduces an unavoidable error — **quantization noise** — bounded by
half a step. Rounding a smooth curve to the nearest level produces the staircase
below; the gap between curve and staircase is the quantization error:

```plot
{"title": "Quantization: a smooth signal rounded to discrete levels", "xLabel": "time t", "yLabel": "amplitude", "xRange": [0, 6.28], "yRange": [-1.2, 1.2], "functions": [{"expr": "sin(x)", "label": "original m(t)", "color": "#2563eb"}, {"expr": "floor(sin(x)*4 + 0.5)/4", "label": "quantized (8 levels)", "color": "#dc2626"}]}
```

The headline result links bits to SNR. For a uniform quantizer the
signal-to-quantization-noise ratio is

$$\mathrm{SNR}_q \approx (6.02\,n + 1.76)\ \text{dB},$$

the famous **"6 dB per bit"** rule: each extra bit roughly doubles the level count
and adds $\approx 6\text{ dB}$ of fidelity. So 8-bit telephony gives $\approx
50\text{ dB}$, 16-bit CD audio $\approx 98\text{ dB}$. PCM trades **bandwidth**
(more bits/sec) for **noise immunity** — and once a signal is bits, it can be
regenerated perfectly at each repeater, the decisive advantage that ended the
analog era.

**Next:** sharing the channel — multiplexing.
