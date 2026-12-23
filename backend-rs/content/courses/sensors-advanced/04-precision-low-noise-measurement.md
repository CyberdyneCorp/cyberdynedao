# Precision & low-noise measurement

Sometimes the signal you want is far **smaller** than the noise around it - a
nanovolt buried in microvolts of hum. Precision measurement is a toolkit of
tricks that recover such signals, used everywhere from gravitational-wave
detectors to medical instruments.

## Averaging: the free lunch (almost)

Random noise is uncorrelated between samples, so averaging $N$ samples improves
SNR by $\sqrt{N}$. It is the simplest precision tool - but it costs **time**, and
it only helps with *random* noise, not systematic offsets.

```plot
{"title": "SNR improvement from averaging N samples", "xLabel": "samples averaged N", "yLabel": "SNR gain (dB)", "xRange": [1, 1000], "yRange": [0, 35], "grid": true, "functions": [{"expr": "10*log10(x)", "label": "10 log10(N) dB"}]}
```

## The lock-in amplifier: the king of small signals

A **lock-in amplifier** measures a signal at a known **reference frequency**,
rejecting everything else - it can pull a signal out of noise a thousand times
larger. The trick is **modulation** then **synchronous detection**:

1. **Modulate** the measurement at a reference frequency $f_{ref}$ (e.g. chop a
   light beam, or excite a bridge with an AC source).
2. **Multiply** the noisy input by a reference at $f_{ref}$ and low-pass filter.
   Only signal components *at* $f_{ref}$ survive; noise at other frequencies
   averages to zero.

This moves your measurement to a quiet part of the spectrum, away from DC drift
and low-frequency **1/f noise** - which dominates near DC:

```plot
{"title": "Noise spectrum: 1/f noise near DC, why we modulate up (slide fref)", "xLabel": "frequency (Hz)", "yLabel": "noise density", "xRange": [1, 1000], "yRange": [0, 6], "grid": true, "controls": [{"name": "fref", "range": [50, 800], "value": 400, "label": "modulation frequency fref"}], "functions": [{"expr": "5/sqrt(x) + 0.5", "label": "1/f + white noise"}, {"expr": "(abs(x-fref)<20)*5", "label": "narrow lock-in band", "color": "#16a34a"}]}
```

## Chopping and auto-zeroing

**Chopper stabilization** rapidly swaps an amplifier's inputs and corrects its
slow **offset and 1/f noise** by modulating the signal above the noisy region,
amplifying, then demodulating back. Chopper and auto-zero op-amps achieve
microvolt-level offsets - essential for thermocouples and bridges.

## And don't forget the basics

All the noise/grounding rules from the Basics course apply with a vengeance:
**shielding**, **guarding**, twisted differential pairs, single-point grounds,
bandwidth-limiting filters, and keeping sensitive nodes low-impedance. Precision
is won at the wiring as much as in the chip.

```matlab
% Synchronous (lock-in) detection: multiply by reference, then low-pass
ref = sin(2*pi*fref*t);
mixed = signal .* ref;            % shifts signal to DC
detected = movmean(mixed, 200);   % low-pass -> amplitude estimate
```

```python
import numpy as np
ref = np.sin(2*np.pi*fref*t)
mixed = signal * ref              # shifts signal to DC
detected = np.convolve(mixed, np.ones(200)/200, mode="same")  # low-pass
```

> **Practical insight:** the single most powerful precision idea is **modulate
> away from DC**: move your measurement to a frequency where the world is quiet,
> measure there, and bring it back. That's the lock-in, the chopper, and AC bridge
> excitation all in one sentence.

**Next:** the sensors inside every modern device - MEMS.
