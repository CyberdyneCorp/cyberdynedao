# FIR filter design

A **Finite Impulse Response (FIR)** filter computes each output as a weighted sum
of the last $M+1$ inputs - no feedback:

$$y[n] = \sum_{k=0}^{M} h[k]\,x[n-k].$$

The coefficients $h[k]$ **are** the impulse response. FIR filters are the
workhorses of audio EQ, image processing, and communications because they are
**always stable** and can have **exactly linear phase**.

## Why linear phase matters

If $h[n]$ is **symmetric**, every frequency is delayed by the *same* amount, so
the filter shifts the signal in time without distorting its shape. That is
crucial for audio (no smearing of transients), ECG/EEG (preserve waveform
morphology), and digital communications (no inter-symbol distortion). The price
is a constant **group delay** of $M/2$ samples.

## The windowing method (the intuitive one)

The ideal lowpass filter has a $\mathrm{sinc}$ impulse response that is infinitely
long. **Truncate** it to $M+1$ taps and you get ripples (Gibbs phenomenon) at the
band edge; **multiply by a window** (Hann, Hamming, Kaiser) to tame them - the
same leakage/side-lobe trade-off as in spectral analysis. The Kaiser window even
gives a formula to hit a target ripple and transition width.

More taps = a **sharper** transition. Slide the tap count and watch the lowpass
edge steepen:

```plot
{"title": "FIR lowpass: more taps -> sharper transition (slide tap count)", "xLabel": "normalized frequency (0 = DC, 1 = Nyquist)", "yLabel": "|H|", "xRange": [0, 1], "yRange": [0, 1.15], "grid": true, "controls": [{"name": "M", "range": [4, 40], "value": 12, "label": "filter order M (taps-1)"}], "functions": [{"expr": "abs(sin((M+1)*pi*(x-0.4)/2 + 0.001)/((M+1)*sin(pi*(x-0.4)/2 + 0.001)))", "label": "|H| (windowed-sinc approx)"}]}
```

## Parks-McClellan (the optimal one)

The **Parks-McClellan** algorithm (a.k.a. Remez exchange, `firpm`/`remez`)
designs the **optimal equiripple** FIR for a given order: it spreads the error
evenly as **equal-height ripples** in the pass and stop bands, giving the
**shortest** filter that meets a spec. It is the professional default when you
have a tight transition and ripple budget.

```mermaid
flowchart LR
  SPEC["spec: bands, ripple, transition"] --> ALG["Parks-McClellan (Remez)"]
  ALG --> H["optimal equiripple h[n]"]
  H --> CONV["y[n] = sum h[k] x[n-k]"]
```

```matlab
M = 40; fc = 0.25;                 % cutoff (x pi rad/sample)
h_win = fir1(M, fc, hamming(M+1)); % windowing method
h_pm  = firpm(M, [0 0.2 0.3 1], [1 1 0 0]);  % Parks-McClellan
[H, w] = freqz(h_win, 1, 512);
```

```python
import numpy as np
M, fc = 40, 0.25                   # cutoff in cycles/sample (0..0.5)
k = np.arange(M+1) - M/2
ideal = 2*fc*np.sinc(2*fc*k)       # ideal lowpass sinc
win = 0.54 - 0.46*np.cos(2*np.pi*np.arange(M+1)/M)  # Hamming
h_win = ideal*win                  # windowed-sinc FIR
w = np.linspace(0, np.pi, 512)
H = np.polyval(h_win[::-1], np.exp(-1j*w)) * np.exp(1j*w*(len(h_win)-1)/2)
```

> **Practical insight:** reach for **windowing** when you want a quick, robust
> filter and can spare taps; reach for **Parks-McClellan** when taps (and hence
> latency and compute) are precious and the spec is tight. Either way, symmetric
> taps buy you linear phase for free.

**Next:** fewer coefficients, sharper cutoffs - IIR design.
