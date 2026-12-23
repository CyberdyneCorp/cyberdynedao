# DAC reconstruction & the zero-order hold

A DAC does not emit ideal impulses; it **holds** each sample value constant until
the next one — a **zero-order hold (ZOH)**. The output is a staircase, not a
smooth wave.

```plot
{"title": "Zero-order hold: a sine reconstructed as a staircase", "xLabel": "time", "yLabel": "amplitude", "xRange": [0, 6.283], "yRange": [-1.3, 1.3], "functions": [{"expr": "sin(x)", "label": "ideal signal", "color": "#94a3b8"}, {"expr": "sin(0.7854*floor(x/0.7854)+0.3927)", "label": "ZOH staircase output", "color": "#2563eb"}]}
```

Holding has a frequency cost. The ZOH multiplies the spectrum by a **sinc**
envelope,

$$H(f) = \operatorname{sinc}\!\left(\frac{f}{f_s}\right) = \frac{\sin(\pi f/f_s)}{\pi f/f_s},$$

which droops toward the band edge (about $-3.9$ dB at Nyquist) and creates
**images** of the signal around multiples of $f_s$:

```plot
{"title": "Sinc droop of the zero-order hold", "xLabel": "frequency / f_s", "yLabel": "gain", "xRange": [0, 3], "yRange": [-0.3, 1.1], "functions": [{"expr": "sin(3.1416*x)/(3.1416*x)", "label": "sinc(f / f_s)", "color": "#2563eb"}], "points": [{"x": 0.5, "y": 0.637, "label": "Nyquist droop", "color": "#dc2626", "size": 6}, {"x": 1, "y": 0, "label": "first image at f_s", "color": "#16a34a", "size": 6}]}
```

Two fixes: a **reconstruction (smoothing) low-pass filter** to kill the images
above $f_s/2$, and **sinc compensation** (a slight pre-emphasis, in the digital
filter or analog stage) to flatten the in-band droop. Higher sample rates push
the images out and shrink the droop.

**Next:** how we actually measure all of this — FFT testing.
