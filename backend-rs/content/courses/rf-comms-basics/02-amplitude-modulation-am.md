# Amplitude modulation (AM)

To send a low-frequency **message** (audio) over the air you ride it on a
high-frequency **carrier**. **Amplitude modulation** does this by letting the
message vary the carrier's amplitude:

$$s(t) = A_c\left[1 + m\,x(t)\right]\cos(2\pi f_c t),$$

where $x(t)$ is the normalized message, $f_c$ the carrier frequency, and $m$ the
**modulation index**. Slide $m$ and watch the envelope grow - past $m = 1$ the
signal **over-modulates** and the envelope distorts:

```plot
{"title": "AM waveform: carrier amplitude follows the message (slide index m)", "xLabel": "time", "yLabel": "amplitude", "xRange": [0, 1], "yRange": [-2.2, 2.2], "grid": true, "controls": [{"name": "m", "range": [0, 1.5], "value": 0.6, "label": "modulation index m"}], "functions": [{"expr": "(1 + m*sin(2*pi*2*x))*cos(2*pi*30*x)", "label": "AM signal", "color": "#2563eb"}, {"expr": "1 + m*sin(2*pi*2*x)", "label": "envelope", "color": "#dc2626"}]}
```

## Sidebands: where the bandwidth goes

Multiplying a carrier $f_c$ by a tone $f_m$ produces components at $f_c \pm f_m$
- the **upper** and **lower sidebands**. A message of bandwidth $B$ therefore
occupies $2B$ around the carrier:

```plot
{"title": "AM spectrum: carrier plus two sidebands", "xLabel": "frequency (kHz)", "yLabel": "amplitude", "xRange": [990, 1010], "yRange": [0, 1.1], "grid": true, "series": [{"points": [[1000, 0], [1000, 1.0]], "label": "carrier", "color": "#2563eb"}, {"points": [[995, 0], [995, 0.4]], "label": "lower sideband", "color": "#16a34a"}, {"points": [[1005, 0], [1005, 0.4]], "label": "upper sideband", "color": "#16a34a"}]}
```

The carrier itself carries **no information** - it just locates the sidebands.
That waste motivates **DSB-SC** (suppress the carrier) and **SSB** (send only
one sideband, halving bandwidth) - the latter beloved by ham radio operators.

## Envelope detection: why AM won early

A conducting **diode** plus an RC low-pass follows the envelope $1 + m\,x(t)$ -
a receiver with almost no parts. That cheap demodulator (the "crystal radio") is
why AM broadcast, born in the 1920s, blanketed the world.

```matlab
fc = 1000; fm = 50; m = 0.6; t = 0:1e-5:0.05;
x = sin(2*pi*fm*t);
s = (1 + m*x).*cos(2*pi*fc*t);     % AM signal
```

```python
import numpy as np
fc, fm, m = 1000, 50, 0.6
t = np.arange(0, 0.05, 1e-5)
x = np.sin(2*np.pi*fm*t)
s = (1 + m*x)*np.cos(2*np.pi*fc*t) # AM signal
```

> **Practical insight:** keep $m \le 1$. Over-modulation clips the envelope,
> splatters energy into adjacent channels, and a simple envelope detector
> recovers garbage.

**Next:** put information in the *angle* instead - FM and PM.
