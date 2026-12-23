# Delta-sigma converters

The **delta-sigma** ($\Delta\Sigma$) converter wins resolution not with precise
components but with **speed and cleverness**: oversample massively, then push the
quantization noise out of the signal band.

## Oversampling plus noise shaping

A 1-bit quantizer is crude, but wrap it in a loop with an **integrator** and
sample very fast, and two things happen:

1. **Oversampling** spreads quantization noise over a wide band, so little lands
   in your narrow signal band.
2. **Noise shaping** - the loop's feedback **high-pass-filters** the quantization
   noise, pushing it up to high frequency where a digital filter removes it. The
   signal passes unshaped.

A first-order loop shapes noise as $|1 - z^{-1}|$; a second-order loop as its
square - steeper. Slide the modulator order and watch the in-band noise plunge:

```plot
{"title": "Delta-sigma noise shaping: noise pushed to high frequency (slide order)", "xLabel": "frequency / fs", "yLabel": "noise gain", "xRange": [0, 0.5], "yRange": [0, 4], "grid": true, "controls": [{"name": "order", "range": [1, 3], "value": 2, "label": "modulator order"}], "functions": [{"expr": "pow(2*abs(sin(3.14159*x)), order)", "label": "noise transfer |NTF|"}]}
```

Near DC the noise gain is tiny; it only rises where the (out-of-band) digital
filter will kill it. Each extra order adds dramatically more in-band SNR for the
same oversampling ratio.

## Decimation: from fast bitstream to slow words

The modulator spits out a fast, coarse (often 1-bit) stream. A **decimation
filter** then low-pass-filters and **downsamples** it to a slow, high-resolution
(e.g. 24-bit) word stream at the Nyquist rate. The modulator is the analog
cleverness; the decimator is the digital heavy lifting.

```mermaid
flowchart LR
  IN["analog in"] --> SUM["subtract (delta)"]
  SUM --> INT["integrate (sigma)"]
  INT --> Q["1-bit quantizer"]
  Q --> OUT["fast bitstream"]
  Q --> DAC["1-bit DAC feedback"]
  DAC --> SUM
  OUT --> DEC["decimation filter -> N-bit words"]
```

## Why it dominates high resolution

Trading speed for accuracy, delta-sigma reaches 20-24 bits with simple, robust
analog (a 1-bit DAC is **inherently linear** - only two points). The price is
latency and a high clock, so it suits **audio, precision instrumentation, and
sensor** measurement rather than fast video.

```spice
* First-order delta-sigma modulator (behavioral, switched-cap integrator + comp)
Eint int 0 VOL='V(int) + V(in) - V(fb)'
Acmp bit int 0 comparator
Efb fb 0 VOL='(V(bit)>0) ? 1 : -1'
.model comparator d_comparator
.tran 1n 100u
```

```python
import numpy as np

fs, fin, n = 1e6, 1e3, 4096
t = np.arange(n) / fs
x = 0.5 * np.sin(2 * np.pi * fin * t)
integ, prev, bits = 0.0, 0.0, np.zeros(n)
for k in range(n):
    integ += x[k] - prev            # delta then sigma (integrate)
    prev = 1.0 if integ > 0 else -1.0
    bits[k] = prev                  # 1-bit shaped output
print("ones fraction:", (bits > 0).mean())
```

**Real-world:** delta-sigma is the architecture in audio ADCs/DACs (your phone,
studio gear), precision weigh scales and thermocouple front-ends, and the
measurement ADCs in lab instruments. The 1-bit-DAC linearity is why CD-quality
audio became cheap.

**Next:** locking frequency and phase - the PLL.
