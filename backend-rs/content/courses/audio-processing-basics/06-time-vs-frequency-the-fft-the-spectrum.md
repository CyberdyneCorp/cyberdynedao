# Time vs frequency: the FFT & the spectrum

A waveform $p(t)$ tells you the pressure at each instant. But the *useful*
information — which notes, which formants, which hiss — lives in its
**frequencies**. The **Fourier transform** rewrites a signal as a sum of
sinusoids; its magnitude is the **spectrum**, energy versus frequency.

Real audio is sampled, so we use the **Discrete Fourier Transform (DFT)**,
computed quickly by the **Fast Fourier Transform (FFT)** in $O(N\log N)$ instead
of $O(N^2)$ — the single most-used algorithm in audio.

A signal that looks like noise in time can be three clean spikes in frequency.
Below is the magnitude spectrum of a sound built from three tones; the peaks are
its three component frequencies:

```plot
{"title": "Magnitude spectrum: three tones show as three peaks", "xLabel": "frequency (Hz)", "yLabel": "magnitude", "xRange": [0, 10], "yRange": [0, 1.2], "functions": [{"expr": "exp(-8*(x-2)^2) + 0.7*exp(-8*(x-5)^2) + 0.4*exp(-8*(x-8)^2)", "label": "|spectrum|", "color": "#2563eb"}], "points": [{"x": 2, "y": 1, "label": "fundamental", "color": "#dc2626", "size": 6}, {"x": 5, "y": 0.7, "color": "#16a34a", "size": 5}, {"x": 8, "y": 0.4, "color": "#16a34a", "size": 5}]}
```

The full signal-processing identity: **time domain and frequency domain are two
views of the same signal**, linked by the FFT and its inverse. Filtering, EQ,
compression and coding all become simple in whichever domain suits them.

**Next:** shaping that spectrum with filters.
