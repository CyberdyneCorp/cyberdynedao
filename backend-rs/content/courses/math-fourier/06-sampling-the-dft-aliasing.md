# Sampling, the DFT & aliasing

Computers store signals as **samples** taken every $T_s$ seconds (sample rate
$f_s = 1/T_s$). The **Discrete Fourier Transform (DFT)** — computed fast by the
**FFT** — gives the spectrum of those samples and is one of the most-used
algorithms in all of engineering.

## The Nyquist limit

You can only faithfully capture frequencies **below half the sample rate**
($f_s/2$, the **Nyquist frequency**). Sample too slowly and a high frequency
masquerades as a low one — **aliasing**. Below, a fast wave (grey) and a slow
wave (red) pass through the *exact same samples* (dots): once sampled, you can't
tell them apart.

```plot
{"title": "Aliasing: too-slow sampling fakes a low frequency", "xLabel": "time (samples at integers)", "yLabel": "amplitude", "xRange": [0, 10], "yRange": [-1.3, 1.3], "functions": [{"expr": "cos(2*pi*0.9*x)", "label": "true: 0.9 cycles/sample", "color": "#94a3b8"}, {"expr": "cos(2*pi*0.1*x)", "label": "alias: 0.1 cycles/sample", "color": "#dc2626"}], "series": [{"points": [[0, 1], [1, 0.809], [2, 0.309], [3, -0.309], [4, -0.809], [5, -1], [6, -0.809], [7, -0.309], [8, 0.309], [9, 0.809], [10, 1]], "label": "samples", "color": "#2563eb"}]}
```

It's the wagon-wheels-spinning-backwards effect in film, and why every ADC has an
**anti-aliasing low-pass filter** before it, and why CD audio samples at 44.1 kHz
(just above twice the ~20 kHz of hearing).

## The DFT

For $N$ samples $x_n$, the DFT gives $N$ frequency bins:

$$X_k = \sum_{n=0}^{N-1} x_n\,e^{-i 2\pi k n / N}.$$

The FFT computes this in $O(N\log N)$ instead of $O(N^2)$ — the difference
between real-time audio and not.

**Next:** shaping signals — filtering & convolution.
