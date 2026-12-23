# The Fourier transform & the frequency domain

The **Fourier transform** generalises the series to *any* signal: it rewrites a
function of **time** as a function of **frequency**, revealing which frequencies
it contains.

$$X(f) = \int_{-\infty}^{\infty} x(t)\,e^{-i 2\pi f t}\,dt.$$

A messy-looking signal in time can be a couple of clean spikes in frequency. Here
a signal is the sum of two tones — change their frequencies in the time view…

```plot
{"title": "A signal = sum of two tones (time domain)", "xLabel": "time", "yLabel": "amplitude", "xRange": [0, 6.283], "yRange": [-2.2, 2.2], "controls": [{"name": "f1", "range": [1, 6], "value": 2, "step": 1, "label": "tone 1 frequency"}, {"name": "f2", "range": [1, 6], "value": 5, "step": 1, "label": "tone 2 frequency"}], "functions": [{"expr": "sin(f1*x) + 0.6*sin(f2*x)", "label": "signal", "color": "#2563eb"}]}
```

…and the **spectrum** shows exactly two spikes at those frequencies, with heights
equal to the amplitudes:

```plot
{"title": "Its spectrum (frequency domain)", "xLabel": "frequency", "yLabel": "magnitude", "xRange": [0, 7], "yRange": [0, 1.3], "controls": [{"name": "f1", "range": [1, 6], "value": 2, "step": 1, "label": "tone 1 frequency"}, {"name": "f2", "range": [1, 6], "value": 5, "step": 1, "label": "tone 2 frequency"}], "vectors": [{"xExpr": "f1", "y": 1, "fromExpr": ["f1", "0"], "label": "tone 1", "color": "#dc2626"}, {"xExpr": "f2", "yExpr": "0.6", "fromExpr": ["f2", "0"], "label": "tone 2", "color": "#16a34a"}]}
```

The frequency domain is where you *see* what a signal is made of — which is why
it powers audio EQ and spectrum analysers, MRI reconstruction, JPEG/MP3
compression (drop the inaudible/invisible frequencies), and vibration analysis.

**Next:** doing this on a computer — sampling, the DFT and aliasing.
