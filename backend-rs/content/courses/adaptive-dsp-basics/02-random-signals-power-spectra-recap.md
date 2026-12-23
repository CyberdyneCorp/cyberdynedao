# Random signals & power spectra recap

Real inputs — speech, noise, interference — are **random signals**, so we describe
them statistically (building on [[Statistical Inference]] and probability).

**Stationarity & moments.** A signal is **wide-sense stationary (WSS)** if its
mean is constant and its autocorrelation $r_{xx}[\ell]=\mathbb{E}\{x[n]x[n-\ell]\}$
depends only on the lag $\ell$, not on absolute time. Then:

- $r_{xx}[0]=\mathbb{E}\{x^2[n]\}$ is the **power** of the signal.
- $r_{xx}[\ell]$ tells us how predictable the signal is from its past — the basis
  of every adaptive predictor.

**The power spectral density (PSD).** The Wiener–Khinchin theorem says the PSD is
the Fourier transform of the autocorrelation:

$$S_{xx}(\omega)=\sum_{\ell} r_{xx}[\ell]\,e^{-j\omega\ell}.$$

**White noise** has $r_{xx}[\ell]=\sigma^2\delta[\ell]$ — flat PSD, no structure to
exploit. **Coloured** signals have peaked spectra: a narrowband interferer is a
spike, and a first-order AR process $x[n]=a\,x[n-1]+e[n]$ has the smooth
low-pass PSD below. Slide the pole $a$ toward 1 and watch the spectrum sharpen:

```plot
{"title": "Power spectrum of an AR(1) signal x[n]=a·x[n−1]+e[n]", "xLabel": "frequency ω", "yLabel": "S(ω)", "xRange": [0.01, 3.14], "yRange": [0, 12], "controls": [{"name": "a", "range": [0, 0.9], "value": 0.6, "label": "pole a"}], "functions": [{"expr": "1/(1 - 2*a*cos(x) + a^2)", "label": "S(ω)", "color": "#2563eb"}]}
```

Adaptive filters exploit exactly this structure: the more coloured the input, the
more there is to predict — and, as we will see, the harder the error surface.

**Next:** the optimal filter for a known spectrum — the Wiener filter.
