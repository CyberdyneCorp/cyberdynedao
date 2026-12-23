# Digital modulation: ASK, FSK, PSK & QAM

Digital modulation maps **bits** onto a carrier by varying one of its three
properties - amplitude, frequency, or phase:

| Scheme | Varies | Bit carried by | Real use |
|--------|--------|----------------|----------|
| **ASK** | amplitude | on/off level | optical fiber, RFID |
| **FSK** | frequency | one of two tones | Bluetooth, old modems |
| **PSK** | phase | phase shift | Wi-Fi, satellite |
| **QAM** | amplitude + phase | a point in the I/Q plane | cable, LTE, Wi-Fi |

Binary phase-shift keying (**BPSK**) flips the carrier $180^\circ$ for a 0 vs a
1. Slide the bit value and watch the phase invert:

```plot
{"title": "BPSK: a bit flips the carrier phase by 180 degrees (slide bit)", "xLabel": "time", "yLabel": "amplitude", "xRange": [0, 1], "yRange": [-1.3, 1.3], "grid": true, "controls": [{"name": "bit", "range": [0, 1], "value": 1, "label": "transmitted bit"}], "functions": [{"expr": "cos(2*pi*5*x + (bit<0.5)*pi)", "label": "BPSK carrier"}]}
```

## The constellation diagram

Plot each symbol as a point in the **I/Q plane** (in-phase vs quadrature) and you
get a **constellation**. More points = more bits per symbol, but points crowd
closer and noise more easily confuses them. **QPSK** packs 2 bits into 4 phases:

```plot
{"title": "QPSK constellation: 4 phases, 2 bits per symbol", "xLabel": "I (in-phase)", "yLabel": "Q (quadrature)", "xRange": [-1.5, 1.5], "yRange": [-1.5, 1.5], "grid": true, "points": [{"x": 0.707, "y": 0.707, "label": "00", "color": "#2563eb", "size": 8}, {"x": -0.707, "y": 0.707, "label": "01", "color": "#2563eb", "size": 8}, {"x": -0.707, "y": -0.707, "label": "11", "color": "#2563eb", "size": 8}, {"x": 0.707, "y": -0.707, "label": "10", "color": "#2563eb", "size": 8}]}
```

**16-QAM** packs **4 bits** into 16 points on a grid - quadrupling data rate over
BPSK at the cost of needing more SNR:

```plot
{"title": "16-QAM constellation: 16 points, 4 bits per symbol", "xLabel": "I", "yLabel": "Q", "xRange": [-4, 4], "yRange": [-4, 4], "grid": true, "points": [{"x": -3, "y": -3, "color": "#16a34a", "size": 6}, {"x": -3, "y": -1, "color": "#16a34a", "size": 6}, {"x": -3, "y": 1, "color": "#16a34a", "size": 6}, {"x": -3, "y": 3, "color": "#16a34a", "size": 6}, {"x": -1, "y": -3, "color": "#16a34a", "size": 6}, {"x": -1, "y": -1, "color": "#16a34a", "size": 6}, {"x": -1, "y": 1, "color": "#16a34a", "size": 6}, {"x": -1, "y": 3, "color": "#16a34a", "size": 6}, {"x": 1, "y": -3, "color": "#16a34a", "size": 6}, {"x": 1, "y": -1, "color": "#16a34a", "size": 6}, {"x": 1, "y": 1, "color": "#16a34a", "size": 6}, {"x": 1, "y": 3, "color": "#16a34a", "size": 6}, {"x": 3, "y": -3, "color": "#16a34a", "size": 6}, {"x": 3, "y": -1, "color": "#16a34a", "size": 6}, {"x": 3, "y": 1, "color": "#16a34a", "size": 6}, {"x": 3, "y": 3, "color": "#16a34a", "size": 6}]}
```

Bits per symbol is $\log_2 M$ for an $M$-point constellation: QPSK gives 2,
16-QAM gives 4, 256-QAM (cable, Wi-Fi 6) gives 8.

```matlab
M = 16; k = log2(M);               % 4 bits/symbol
bits = [1 0 1 1];
I = 2*bits(1) - 1; Q = 2*bits(3) - 1;   % map to I/Q (toy)
sym = I + 1j*Q;
```

```python
import numpy as np
M = 16; k = np.log2(M)             # 4 bits/symbol
bits = [1, 0, 1, 1]
I = 2*bits[0] - 1; Q = 2*bits[2] - 1
sym = I + 1j*Q
```

> **Practical insight:** modern links **adapt** the constellation to the channel
> - 256-QAM when SNR is high (close to the router), dropping to QPSK at the cell
> edge. Denser constellations need more SNR for the same error rate.

**Next:** the pulse shape that decides how much bandwidth those symbols cost.
