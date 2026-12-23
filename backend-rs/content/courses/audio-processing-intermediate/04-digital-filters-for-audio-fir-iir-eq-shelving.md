# Digital filters for audio: FIR, IIR, EQ & shelving

A digital filter computes each output sample from recent inputs (and outputs).
Two families:

- **FIR (finite impulse response)** — output is a weighted sum of past *inputs*:
  $y[n] = \sum_{k=0}^{M} b_k\,x[n-k]$. Always stable; can have exactly **linear
  phase** (no frequency-dependent delay) — prized for audio. Cost: many taps for a
  sharp response.
- **IIR (infinite impulse response)** — also feeds back past *outputs*:
  $y[n] = \sum b_k x[n-k] - \sum a_k y[n-k]$. Very efficient (a sharp cut in a few
  taps) but can be unstable and has nonlinear phase. Digital versions of classic
  Butterworth / Chebyshev analog filters.

**Shelving and peaking filters** are the EQ building blocks. A **low-shelf**
boosts/cuts everything below a corner; a **high-shelf** does the highs; a
**peaking (bell)** filter boosts a band around a centre. Here a low-shelf adds
bass below the corner while leaving the highs flat — drag the gain:

```plot
{"title": "Low-shelf EQ: boost the lows, leave highs flat", "xLabel": "frequency (rel.)", "yLabel": "gain", "xRange": [0, 10], "yRange": [0, 3], "controls": [{"name": "g", "range": [0.5, 2.5], "value": 2, "label": "low-shelf gain"}], "functions": [{"expr": "1 + (g-1)/(1+(x/2)^2)", "label": "|H(f)| low-shelf", "color": "#2563eb"}, {"expr": "1", "label": "flat (0 dB)", "color": "#94a3b8"}]}
```

Choose FIR when phase linearity matters (mastering, crossovers), IIR when CPU is
tight (real-time EQ on every channel). A bank of shelving + peaking IIR filters is
exactly a studio parametric equalizer.

**Next:** effects that work in time — reverb, delay and dynamics.
