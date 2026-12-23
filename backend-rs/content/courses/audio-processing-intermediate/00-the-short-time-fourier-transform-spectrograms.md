# The short-time Fourier transform & spectrograms

A single FFT of a whole song tells you *which* frequencies are present but not
*when*. Speech and music change constantly, so we chop the signal into short,
overlapping **frames** (e.g. $20\!-\!40\,\text{ms}$), window each one, and FFT it. That
is the **short-time Fourier transform (STFT)**:

$$X(m, f) = \sum_n x[n]\,w[n - mH]\,e^{-j 2\pi f n},$$

where $w$ is the window and $H$ the **hop** between frames. Stack the magnitude
spectra into an image — time across, frequency up, energy as colour — and you
have a **spectrogram**, the central display of all speech and audio analysis.

**The fundamental trade-off.** A *long* window gives fine **frequency**
resolution but smears **time**; a *short* window does the reverse. You cannot win
both — this is the time–frequency uncertainty principle. Below, a short window
(wide in frequency) vs a long one (narrow), same energy:

```plot
{"title": "Window length trades time vs frequency resolution", "xLabel": "frequency (rel.)", "yLabel": "spectral magnitude", "xRange": [-5, 5], "yRange": [0, 1.2], "functions": [{"expr": "exp(-0.5*x^2)", "label": "short window → wide (poor freq. res.)", "color": "#2563eb"}, {"expr": "exp(-4*x^2)", "label": "long window → narrow (poor time res.)", "color": "#dc2626"}]}
```

Choosing frame length, hop and window is the first decision in any
spectrogram-based pipeline (speech recognition, music analysis, denoising).

**Next:** why windows matter and what happens without them.
