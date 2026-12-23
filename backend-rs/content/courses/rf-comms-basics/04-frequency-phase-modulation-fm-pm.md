# Frequency & phase modulation (FM/PM)

AM is fragile: noise adds to amplitude, and AM lives in amplitude. **Angle
modulation** instead encodes the message in the carrier's **phase** or
**frequency**, which a receiver can clip and limit clean - so it shrugs off
amplitude noise. That is why **FM radio** sounds hiss-free where AM crackles.

- **Phase modulation (PM):** phase follows the message, $\phi(t) = k_p\,x(t)$.
- **Frequency modulation (FM):** *instantaneous frequency* follows the message,
  $f(t) = f_c + k_f\,x(t)$, so the phase is its integral.

$$s_{FM}(t) = A_c\cos\!\left(2\pi f_c t + 2\pi k_f\!\int_0^t x(\tau)\,d\tau\right).$$

Slide the **deviation**: more deviation squeezes the cycles tighter on message
peaks and stretches them in the troughs:

```plot
{"title": "FM waveform: frequency follows the message (slide deviation)", "xLabel": "time", "yLabel": "amplitude", "xRange": [0, 1], "yRange": [-1.4, 1.4], "grid": true, "controls": [{"name": "beta", "range": [0, 8], "value": 4, "label": "deviation / beta"}], "functions": [{"expr": "cos(2*pi*20*x + beta*sin(2*pi*2*x))", "label": "FM signal"}]}
```

## Bandwidth: Carson's rule

Angle modulation spreads energy over many sidebands. **Carson's rule** estimates
the bandwidth from the peak frequency deviation $\Delta f$ and the highest
message frequency $f_m$:

$$B \approx 2(\Delta f + f_m).$$

Wideband FM trades **bandwidth for noise immunity** - broadcast FM uses $\pm 75$
kHz deviation in a $200$ kHz channel to sound pristine.

```mermaid
flowchart LR
  MSG["message x(t)"] --> INT["integrate (FM only)"]
  INT --> VCO["phase = carrier + k * signal"]
  VCO --> OUT["angle-modulated carrier"]
```

```matlab
fc = 2000; fm = 100; kf = 600; t = 0:1e-5:0.05;
x = sin(2*pi*fm*t);
phi = 2*pi*kf*cumsum(x)*1e-5;      % integrate the message
s = cos(2*pi*fc*t + phi);          % FM signal
```

```python
import numpy as np
fc, fm, kf = 2000, 100, 600
t = np.arange(0, 0.05, 1e-5)
x = np.sin(2*np.pi*fm*t)
phi = 2*np.pi*kf*np.cumsum(x)*1e-5 # integrate the message
s = np.cos(2*np.pi*fc*t + phi)     # FM signal
```

> **Practical insight:** FM/PM are the backbone of analog two-way radio, the
> first cellular systems, and the **subcarriers** of digital schemes. The price
> for noise immunity is bandwidth - and a threshold below which FM fails sharply.

**Next:** crossing into the digital world - sampling, quantization, and PCM.
