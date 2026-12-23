# Spectral estimation

A single FFT of a noisy, finite record is a **terrible** spectrum estimate - it
is wildly variable and biased by leakage. **Spectral estimation** is the science
of getting a trustworthy estimate of the **power spectral density (PSD)**, the
distribution of power over frequency. It powers radar, vibration monitoring,
speech, radio astronomy, and EEG analysis.

## The periodogram and its flaw

The **periodogram** is just the squared FFT magnitude:

$$\hat{S}(f) = \frac{1}{N}\,|X(f)|^2.$$

Its fatal flaw: its **variance does not shrink** as you collect more data - more
samples give finer resolution but an equally jagged, noisy estimate. You must
**average** to tame it.

## Welch's method: average to reduce variance

**Welch's method** is the practical default: chop the signal into **overlapping
segments**, window each, periodogram each, and **average** the periodograms.
Averaging $K$ segments cuts the variance by about $K$ - the spectrum smooths out -
at the cost of coarser frequency resolution (shorter segments). It is the
**bias-variance trade-off** in spectral form. More averages give a smoother PSD:

```plot
{"title": "Welch averaging smooths a noisy spectrum (slide # of segments)", "xLabel": "frequency bin", "yLabel": "PSD estimate", "xRange": [0, 50], "yRange": [0, 1.4], "grid": true, "controls": [{"name": "K", "range": [1, 20], "value": 4, "label": "segments averaged K"}], "functions": [{"expr": "0.6 + 0.5*exp(-((x-25)/4)^2) + (0.5/sqrt(K))*sin(2*x)", "label": "PSD (ripple ~ 1/sqrt(K))"}]}
```

```mermaid
flowchart LR
  SIG["long signal"] --> SEG["overlapping segments"]
  SEG --> WIN["window each"]
  WIN --> PER["periodogram each"]
  PER --> AVG["average -> Welch PSD"]
```

## Parametric (model-based) methods

Instead of transforming the data, **fit a model** and read the spectrum from its
parameters. The **autoregressive (AR)** model assumes the signal is white noise
through an all-pole filter; solve the **Yule-Walker** equations (or use
Burg's method) for the coefficients. AR methods give **sharp peaks from short
records** - excellent when you know the signal is a few sinusoids/resonances
(speech formants, vibration modes), but they can hallucinate peaks if the model
order is wrong. **MUSIC** and **ESPRIT** are subspace methods that resolve
closely spaced sinusoids beyond the FFT's resolution limit.

```matlab
[Pxx, f] = pwelch(x, hann(256), 128, 512, fs);   % Welch PSD
arc = arburg(x, 12);                              % 12th-order AR (Burg)
[Har, fa] = freqz(1, arc, 512, fs);               % AR spectrum (all-pole)
```

```python
import numpy as np
seg, nover = 256, 128
win = np.hanning(seg); step = seg - nover
psd = np.zeros(seg//2 + 1)
count = 0
for start in range(0, len(x)-seg+1, step):
    Xs = np.fft.rfft(x[start:start+seg]*win)
    psd += (np.abs(Xs)**2)                        # accumulate periodograms
    count += 1
psd /= count                                      # Welch average
f = np.fft.rfftfreq(seg, 1/fs)
```

> **Practical insight:** for a robust general PSD use **Welch** (longer segments
> = better resolution, more segments = less variance - you cannot max both at a
> fixed record length). Reach for **AR/MUSIC** only when you genuinely have a few
> narrow tones and a short record, and always sanity-check the model order.

**Next:** DSP that moves data - communications.
