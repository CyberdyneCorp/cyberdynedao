# Filtering basics

A **filter** is an LTI system that keeps some frequencies and rejects others.
Four canonical shapes:

| Filter | Keeps | Use |
|--------|-------|-----|
| Low-pass | low freqs | smoothing, anti-alias, bass |
| High-pass | high freqs | removing drift/DC, treble |
| Band-pass | a band | tuning a radio station |
| Band-stop (notch) | all but a band | killing 50/60 Hz mains hum |

```plot
{"title": "Ideal filter magnitude responses", "xLabel": "frequency", "yLabel": "|H(f)|", "xRange": [0, 10], "yRange": [-0.1, 1.2], "grid": true, "functions": [{"expr": "(x<3)*1", "label": "low-pass", "color": "#2563eb"}, {"expr": "(x>6)*1", "label": "high-pass", "color": "#dc2626"}, {"expr": "(x>3)*(x<6)*1", "label": "band-pass", "color": "#16a34a"}]}
```

## The simplest filter: a moving average

Averaging $M$ neighbours is a low-pass filter — it smooths fast wiggles (noise)
while keeping the slow trend. It's convolution with $h = \tfrac{1}{M}[1,1,\dots,1]$.

```matlab
M = 15;  h = ones(1, M)/M;
y = conv(noisy, h, 'same');      % smoothed
```

```python
import numpy as np
M = 15;  h = np.ones(M)/M
y = np.convolve(noisy, h, mode="same")   # smoothed
```

The longer the window $M$, the smoother the output — but the more it lags and
blurs real features. Filter design (next course) is about making that trade-off
precisely in the frequency domain.

**Next:** check your knowledge, then move on to transforms and filter design.
