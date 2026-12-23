\
# Decibels, cutoff & roll-off: reading a Bode plot

Filter response is read on a **Bode plot**: magnitude in **decibels** versus
frequency.

- **Decibel** of a voltage ratio: $|H|_{\mathrm{dB}} = 20\log_{10}|H|$. So a gain
  of $1$ is $0\,$dB, $0.707$ is $-3\,$dB, $0.5$ is $-6\,$dB, $0.1$ is $-20\,$dB.
- **Cutoff frequency** $\omega_c$ — where the magnitude has fallen to
  $1/\sqrt2 \approx 0.707$ of its passband value, i.e. **$-3\,$dB** (half power).
- **Roll-off** — the slope in the stopband, measured in **dB/decade** (per ×10 in
  frequency) or **dB/octave** (per ×2). A first-order filter rolls off at
  $-20\,$dB/decade ($-6\,$dB/octave); each extra order adds another $-20$.

The $-3\,$dB point (red) is the agreed border between passband and stopband:

```plot
{"title": "Cutoff is the −3 dB point (|H| = 0.707)", "xLabel": "ω/ωc", "yLabel": "|H|", "xRange": [0, 5], "yRange": [0, 1.1], "functions": [{"expr": "1/sqrt(1+x^2)", "label": "first-order low-pass", "color": "#2563eb"}], "points": [{"x": 1, "y": 0.707, "label": "−3 dB cutoff", "color": "#dc2626", "size": 7}]}
```

Because Bode plots use a logarithmic frequency axis, the asymptotes become
straight lines and you can sketch a response by hand from poles and zeros alone.

**Next:** the simplest real filters — passive RC and RL.
