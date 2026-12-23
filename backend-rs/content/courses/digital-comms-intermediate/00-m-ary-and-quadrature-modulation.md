# M-ary and quadrature modulation

BPSK sends 1 bit per symbol; QPSK sends 2. To go faster in the same bandwidth,
pack **more points** into the I/Q plane. An **M-ary** scheme carries
$\log_2 M$ bits per symbol.

## M-PSK and QAM

- **M-PSK** spreads $M$ points evenly around a circle (8-PSK = 3 bits/symbol).
  Beyond 8-PSK the points crowd and errors rise.
- **QAM** (Quadrature Amplitude Modulation) uses a **grid** of points, varying
  *both* amplitude and phase. 16-QAM = 4 bits/symbol, 64-QAM = 6, 256-QAM = 8.
  Wi-Fi 6 and 5G push to 1024-QAM (10 bits/symbol) on clean links.

Slide the order and watch a square QAM grid grow denser (points get closer, so
you need a cleaner channel):

```plot
{"title": "QAM grid spacing shrinks as order M grows", "xLabel": "log2(M) bits/symbol", "yLabel": "min distance / scale", "xRange": [2, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1/(sqrt(pow(2, x)) - 1)", "label": "min distance ~ 1/(sqrt(M)-1)"}]}
```

Here is a 16-QAM constellation (4 bits per symbol):

```plot
{"title": "16-QAM constellation (4 bits/symbol)", "xLabel": "I", "yLabel": "Q", "xRange": [-4, 4], "yRange": [-4, 4], "grid": true, "points": [{"x": -3, "y": 3, "color": "#2563eb"}, {"x": -1, "y": 3, "color": "#2563eb"}, {"x": 1, "y": 3, "color": "#2563eb"}, {"x": 3, "y": 3, "color": "#2563eb"}, {"x": -3, "y": 1, "color": "#2563eb"}, {"x": -1, "y": 1, "color": "#2563eb"}, {"x": 1, "y": 1, "color": "#2563eb"}, {"x": 3, "y": 1, "color": "#2563eb"}, {"x": -3, "y": -1, "color": "#2563eb"}, {"x": -1, "y": -1, "color": "#2563eb"}, {"x": 1, "y": -1, "color": "#2563eb"}, {"x": 3, "y": -1, "color": "#2563eb"}, {"x": -3, "y": -3, "color": "#2563eb"}, {"x": -1, "y": -3, "color": "#2563eb"}, {"x": 1, "y": -3, "color": "#2563eb"}, {"x": 3, "y": -3, "color": "#2563eb"}]}
```

## Bit-to-symbol mapping and Gray coding

When noise nudges a received point into a neighboring cell, you want as **few
bits** wrong as possible. **Gray coding** assigns bit patterns so adjacent
symbols differ in exactly **one** bit -- so the most likely error flips only one
bit, roughly halving the BER for the same symbol error rate.

```matlab
M = 16;                      % 16-QAM
k = log2(M);                 % 4 bits/symbol
g = bitxor(0:M-1, floor((0:M-1)/2));   % binary -> Gray code
```

```python
import numpy as np
M = 16
k = int(np.log2(M))          # 4 bits/symbol
idx = np.arange(M)
gray = idx ^ (idx >> 1)      # binary -> Gray code
```

> **Practical insight:** higher QAM needs a higher SNR. Adaptive systems (Wi-Fi,
> LTE, DOCSIS cable) measure the link and **switch** modulation/coding on the fly
> -- QPSK at the cell edge, 256-QAM up close.

**Next:** how that choice trades error rate against bandwidth.
