# Sampling, quantization & PCM

A microphone, a camera sensor, a temperature probe -- all produce **analog**
signals. To send them digitally we run an **ADC**: sample in time, then quantize
in amplitude.

## Sampling: the Nyquist rate

Sample a signal of bandwidth $B$ at rate $f_s$. The **Nyquist-Shannon** theorem
says you recover it perfectly only if

$$f_s \geq 2B.$$

Sample too slowly and high frequencies fold down to masquerade as low ones --
**aliasing**. Slide the sampling rate and watch a fast tone alias into a slow
imposter once you drop below the Nyquist rate:

```plot
{"title": "Aliasing: a 5 Hz tone seen through a sampler (slide fs)", "xLabel": "time (s)", "yLabel": "amplitude", "xRange": [0, 1], "yRange": [-1.3, 1.3], "grid": true, "controls": [{"name": "fs", "range": [4, 40], "value": 8, "label": "sample rate fs (Hz)"}], "functions": [{"expr": "sin(2*pi*5*x)", "label": "true 5 Hz tone", "color": "#94a3b8"}, {"expr": "sin(2*pi*5*round(x*fs)/fs)", "label": "reconstructed from samples", "color": "#dc2626"}]}
```

This is why telephone audio is sampled at 8 kHz (it carries 0-4 kHz speech) and
CD audio at 44.1 kHz (above $2 \times 20$ kHz hearing).

## Quantization: bits cost SNR

Round each sample to one of $2^n$ levels with an $n$-bit quantizer. The rounding
error behaves like noise, and for a full-scale signal the **signal-to-quantization-
noise ratio** is the famous "6 dB per bit" rule:

$$\text{SQNR}_{dB} \approx 6.02\,n + 1.76.$$

Slide the bit depth and watch SQNR climb 6 dB per bit:

```plot
{"title": "Quantization SQNR vs bit depth (6 dB per bit)", "xLabel": "bits n", "yLabel": "SQNR (dB)", "xRange": [1, 16], "yRange": [0, 100], "grid": true, "functions": [{"expr": "6.02*x + 1.76", "label": "SQNR = 6.02 n + 1.76"}]}
```

## PCM and companding

**Pulse-Code Modulation** is sample + quantize + binary-encode -- the format of
the classic digital phone network. Because quiet speech needs fine steps but
loud speech does not, telephony **compands** (compress then expand) with the
**mu-law** (North America) or **A-law** (Europe) curve: a logarithmic step size
that gives near-constant SNR across a wide loudness range.

```matlab
n = 8;                       % 8-bit PCM (telephone)
sqnr_db = 6.02*n + 1.76;     % ~ 49.8 dB
mu = 255;                    % mu-law companding parameter
y = sign(x).*log(1+mu*abs(x))/log(1+mu);
```

```python
import numpy as np
n = 8                              # 8-bit PCM
sqnr_db = 6.02*n + 1.76            # ~ 49.8 dB
mu = 255
y = np.sign(x)*np.log(1+mu*np.abs(x))/np.log(1+mu)
```

> **Practical insight:** always put an **anti-alias filter** (analog low-pass)
> *before* the ADC. Once aliasing happens, no later processing can undo it.

**Next:** shaping the bits into pulses that fit the channel.
