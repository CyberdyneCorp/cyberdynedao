\
# Power spectral density & Wiener-Khinchin

How is a random process's power spread across frequency? The **power spectral
density (PSD)** $S_X(f)$ answers this, and the **Wiener-Khinchin theorem** says
it is simply the Fourier transform of the autocorrelation:

$$S_X(f) = \int_{-\infty}^{\infty} R_X(\tau)\, e^{-j 2\pi f \tau}\,d\tau, \qquad R_X(\tau) = \int_{-\infty}^{\infty} S_X(f)\, e^{j 2\pi f \tau}\,df.$$

Consequences:
- $S_X(f) \ge 0$ for all $f$ (power cannot be negative).
- **Total average power** is the area under the PSD, which equals zero-lag
  autocorrelation:

$$E[X^2] = R_X(0) = \int_{-\infty}^{\infty} S_X(f)\,df.$$

- For real processes $S_X(f)$ is **even** in $f$.

Example: the autocorrelation $R_X(\tau) = e^{-|\tau|}$ transforms to the
**Lorentzian** PSD $S_X(f) = \dfrac{2}{1 + (2\pi f)^2}$ — a low-pass shape. **White
noise**, by contrast, has $S_X(f) = N_0/2$, flat for all $f$:

```plot
{"title": "Power spectral density: low-pass process vs white noise", "xLabel": "frequency f", "yLabel": "S_X(f)", "xRange": [-3, 3], "yRange": [0, 2.2], "functions": [{"expr": "2/(1 + (2*pi*x)^2)", "label": "Lorentzian (R=e^-|τ|)", "color": "#2563eb"}, {"expr": "0.5", "label": "white noise N0/2", "color": "#dc2626"}]}
```

A narrow autocorrelation ⇄ a wide spectrum, and vice versa: the same
time-frequency trade-off you know from deterministic Fourier analysis.

**Next:** sending such a process through a filter.
