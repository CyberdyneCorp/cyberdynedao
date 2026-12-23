# High-resolution spectral estimation (parametric, AR)

The FFT periodogram from the Basics recap is simple but **resolution-limited**
(by the window length) and **noisy** (its variance doesn't shrink with more data).
**Parametric** methods do better by *assuming a model* for the signal and fitting
its few parameters — trading a modelling assumption for sharp, low-variance peaks.

**Autoregressive (AR) modelling.** Model the signal as the output of an all-pole
filter driven by white noise:

$$x[n]=-\sum_{k=1}^{p} a_k\,x[n-k] + e[n]\;\;\Longrightarrow\;\; S_{\text{AR}}(\omega)=\frac{\sigma_e^2}{\big|1+\sum_k a_k e^{-j\omega k}\big|^2}.$$

Fit the coefficients $a_k$ by solving the **Yule–Walker (normal!) equations**
$\mathbf{R}\mathbf{a}=-\mathbf{r}$ — the *same* autocorrelation-matrix solve as Wiener
filtering, computed fast by the **Levinson–Durbin recursion**. AR estimation is
**linear prediction**: $a_k$ are the coefficients that best predict $x[n]$ from its
past, and the poles of the resulting filter sit under the spectral peaks. With a
short data record, AR resolves two close tones the periodogram merges into one hump:

```plot
{"title": "AR (all-pole) spectrum: sharp peaks where the periodogram blurs", "xLabel": "frequency ω", "yLabel": "S(ω)", "xRange": [0.01, 3.14], "yRange": [0, 14], "controls": [{"name": "r", "range": [0.7, 0.97], "value": 0.9, "label": "pole radius (sharpness)"}], "functions": [{"expr": "1/(1 - 2*r*cos(x-1.0) + r^2) + 1/(1 - 2*r*cos(x-1.5) + r^2)", "label": "S_AR(ω): two close tones", "color": "#2563eb"}]}
```

**The family.**

- **AR (all-pole)** — best for spectra with sharp peaks (sinusoids, resonances);
  the dominant choice (speech LPC, radar).
- **MA (all-zero)** — for spectra with deep nulls.
- **ARMA** — both; most general, harder to fit.

**Pisarenko / MUSIC for line spectra.** When the signal is *pure sinusoids in
noise*, the **subspace** estimators from the DOA lesson port directly to frequency:
eigen-decompose the autocorrelation matrix and read peaks off the noise subspace —
super-resolution in frequency, exactly mirroring super-resolution in angle.

**Trade-off:** parametric power depends on the **model order** $p$. Too small under-
fits (merged peaks); too large invents spurious peaks. Order-selection (AIC/MDL)
chooses it — the spectral cousin of estimating $K$ in MUSIC.

**Next:** put it all together in a case study.
