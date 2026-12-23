# The DAC & signal reconstruction

The **digital-to-analog converter** (DAC) does the inverse of the ADC: it turns a
stream of numbers back into a voltage. It is how a music player makes sound, how
a microcontroller generates a control voltage, and how a function generator
builds waveforms.

## Zero-order hold: the staircase

The simplest and most common DAC behaviour is the **zero-order hold** (ZOH): each
sample's value is *held constant* until the next sample arrives, producing a
**staircase** approximation of the smooth signal.

```plot
{"title": "Zero-order hold: held samples approximate a sine (slide samples/cycle)", "xLabel": "time (samples)", "yLabel": "amplitude", "xRange": [0, 20], "yRange": [-1.3, 1.3], "grid": true, "controls": [{"name": "n", "range": [4, 16], "value": 8, "label": "samples per cycle"}], "functions": [{"expr": "sin(2*pi*x/20)", "label": "ideal", "color": "#94a3b8"}, {"expr": "sin(2*pi*floor(x*n/20)/n)", "label": "ZOH staircase", "color": "#2563eb"}]}
```

## Why the staircase needs filtering

The staircase contains the wanted signal **plus** high-frequency images
(harmonics of the sample rate). A **reconstruction filter** (a low-pass after the
DAC) smooths the steps and removes those images, recovering the intended smooth
waveform. The ZOH itself also imposes a gentle $\mathrm{sinc}$-shaped droop:

$$H_{ZOH}(f) = \mathrm{sinc}\!\left(\frac{f}{f_s}\right) = \frac{\sin(\pi f / f_s)}{\pi f / f_s}.$$

This sinc roll-off slightly attenuates the top of the band - high-end DACs
compensate for it digitally:

```plot
{"title": "Zero-order-hold sinc droop across the band", "xLabel": "frequency / fs", "yLabel": "gain", "xRange": [0, 0.5], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "abs(sin(pi*x)/(pi*x))", "label": "sinc(f/fs) ZOH response"}]}
```

```mermaid
flowchart LR
  D["digital samples"] --> DAC["DAC (zero-order hold)"]
  DAC --> LPF["reconstruction low-pass"]
  LPF --> OUT["smooth analog out"]
```

## DAC architectures (briefly)

- **R-2R ladder** - a resistor network sums binary-weighted contributions; simple
  and fast.
- **Sigma-delta** - oversamples and noise-shapes, like its ADC cousin; standard
  in audio for high resolution at low cost.
- **PWM as a poor man's DAC** - a microcontroller toggles a pin fast and an RC
  filter averages it into an analog level.

```matlab
fs = 8; t = 0:1/fs:1-1/fs;
x = sin(2*pi*t);                  % 8 samples of one cycle
held = repelem(x, 4);             % crude zero-order hold (4x upsample)
```

```python
import numpy as np
fs = 8; t = np.arange(0, 1, 1/fs)
x = np.sin(2*np.pi*t)             # 8 samples of one cycle
held = np.repeat(x, 4)            # crude zero-order hold
```

> **Practical insight:** a DAC without a reconstruction filter sounds and behaves
> "edgy" because of the image frequencies. The ZOH plus a good low-pass is what
> makes the output smooth.

**Next:** the rule you must never break - the sampling theorem.
