# Channel impairments

The pristine AWGN channel is a teaching fiction. Real wireless links suffer
**fading**, and real receivers must fight **distortion** and align their clocks
-- **equalization** and **synchronization**.

## Multipath and fading

A radio signal reaches the receiver via many paths (direct, reflected off walls,
buildings, the ground). They add with different delays and phases -- sometimes
constructively, sometimes destructively. The result is **fading**: the received
amplitude fluctuates, deeply and randomly, as you move. Watch a fading envelope
deep-fade as you move through a standing-wave pattern (press Play):

```plot
{"title": "Multipath fading envelope along a path (press Play)", "xLabel": "distance (wavelengths)", "yLabel": "received amplitude", "xRange": [0, 12], "yRange": [0, 2.4], "grid": true, "animate": {"param": "t", "range": [0, 12], "label": "position"}, "functions": [{"expr": "abs(1 + 0.9*cos(2*pi*x) + 0.5*sin(2*pi*1.7*x))", "label": "|received| vs position", "color": "#2563eb"}], "points": [{"xExpr": "t", "yExpr": "abs(1 + 0.9*cos(2*pi*t) + 0.5*sin(2*pi*1.7*t))", "label": "you are here", "color": "#dc2626", "size": 7, "trail": true}]}
```

- **Flat fading** scales the whole signal; **frequency-selective** fading distorts
  it (different frequencies fade differently), causing ISI.
- **Doppler** from motion spreads the signal in frequency and sets how fast the
  fade changes.

## Equalization: undo the channel

A frequency-selective channel smears symbols (ISI). An **equalizer** estimates
the channel and applies its inverse so the eye reopens. Forms range from a simple
**zero-forcing** filter to an **adaptive** LMS/RLS equalizer that tracks a
changing channel, to the per-subcarrier equalizer that makes **OFDM** so elegant
(Advanced course).

## Synchronization: line up in time, frequency, and phase

Before detection the receiver must lock onto the signal:

| Sync type | What it aligns | Tool |
|-----------|----------------|------|
| **Carrier** | frequency + phase of the carrier | PLL, Costas loop |
| **Symbol/timing** | the sampling instant | early-late, Gardner |
| **Frame** | where a packet starts | known preamble/pilot |

```mermaid
flowchart LR
  RX["received"] --> CS["carrier sync (PLL)"]
  CS --> TS["timing sync"]
  TS --> EQ["equalizer"]
  EQ --> DET["detector"]
```

```matlab
% Two-tap multipath channel then a zero-forcing equalizer
h = [1 0.5];                 % channel impulse response
heq = [1 -0.5 0.25 -0.125];  % truncated inverse (1/(1+0.5 z^-1))
```

```python
import numpy as np
h = np.array([1.0, 0.5])           # channel
heq = np.array([1, -0.5, 0.25, -0.125])  # truncated zero-forcing inverse
```

> **Practical insight:** pilots and preambles are not wasted overhead -- they are
> how the receiver learns the channel and clock. GPS, Wi-Fi, and LTE all spend a
> few percent of the air time on known reference symbols.

**Next:** put modulation and capacity together in code.
