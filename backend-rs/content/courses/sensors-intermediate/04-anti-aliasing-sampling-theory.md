# Anti-aliasing & sampling theory

There is one rule in data acquisition you can never cheat: the **Nyquist-Shannon
sampling theorem**. Break it and your data lies to you in a way no amount of
processing can fix.

## The Nyquist rate

To capture a signal faithfully, you must sample at **more than twice** its
highest frequency component:

$$f_s > 2 f_{max}, \qquad f_{Nyquist} = \frac{f_s}{2}.$$

Anything above $f_s/2$ does not simply get lost - it **folds back** (aliases) and
masquerades as a *lower* frequency, contaminating your data. The classic example
is a wagon wheel that appears to spin backwards on film.

## Aliasing in one picture

A high-frequency sine, sampled too slowly, looks identical to a low-frequency
one. Slide the true frequency up past Nyquist and watch the apparent (aliased)
frequency fold back down:

```plot
{"title": "Aliasing: true vs apparent frequency for fs = 10 (slide true f)", "xLabel": "true frequency f (Hz)", "yLabel": "apparent frequency (Hz)", "xRange": [0, 20], "yRange": [0, 6], "grid": true, "controls": [{"name": "fs", "range": [8, 12], "value": 10, "label": "sample rate fs (Hz)"}], "functions": [{"expr": "abs(x - fs*round(x/fs))", "label": "apparent (folded) frequency"}]}
```

Notice the apparent frequency rises to $f_s/2$, then folds back down - that fold
is the alias. Below Nyquist the line is just $y = x$ (faithful); above it, lies.

## The anti-aliasing filter

Since aliasing is irreversible *after* sampling, you must remove the offending
high frequencies **before** the ADC with an analog low-pass **anti-aliasing
filter**, with its cutoff below $f_s/2$. This is a hard analog requirement - no
DSP can undo aliasing once it's happened.

```mermaid
flowchart LR
  S["sensor signal"] --> AAF["anti-alias low-pass (below fs/2)"]
  AAF --> ADC["ADC at fs"]
  ADC --> DSP["digital processing"]
```

## Oversampling and decimation

Sampling **much faster** than Nyquist (oversampling) spreads the fixed
quantization noise power over a wider band, so less of it lands in your signal
band. Then **decimating** (digitally low-pass filtering and downsampling) keeps
the signal but discards the out-of-band noise. The payoff: every **4x**
oversampling adds about **1 bit** of resolution.

$$\Delta\text{ENOB} = \tfrac{1}{2}\log_2(\text{OSR}).$$

```plot
{"title": "Oversampling resolution gain: extra bits vs oversampling ratio", "xLabel": "oversampling ratio OSR", "yLabel": "extra effective bits", "xRange": [1, 256], "yRange": [0, 4.5], "grid": true, "functions": [{"expr": "0.5*log2(x)", "label": "+0.5 log2(OSR) bits"}]}
```

```matlab
fmax = 1000;                      % highest signal frequency
fs_min = 2*fmax;                  % Nyquist rate (use margin in practice)
OSR = 64;
extra_bits = 0.5*log2(OSR);       % +3 bits
```

```python
import numpy as np
fmax = 1000
fs_min = 2*fmax
OSR = 64
extra_bits = 0.5*np.log2(OSR)     # +3 bits
```

> **Practical insight:** in real life sample at **5-10x** the highest frequency,
> not the bare 2x - it relaxes the anti-aliasing filter and leaves margin. The
> 2x figure is a hard floor, never a target.

**Next:** cleaning up the sampled data - digital filtering.
