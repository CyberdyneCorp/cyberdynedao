# Frequency modulation (FM) & Carson's rule

Instead of varying amplitude, **angle modulation** varies the *phase* of the
carrier. In **frequency modulation (FM)** the **instantaneous frequency**
deviates in proportion to the message:

$$f_i(t) = f_c + k_f\,m(t),\qquad
s(t) = A_c\cos\!\Big(2\pi f_c t + 2\pi k_f\!\int_0^t m(\tau)\,d\tau\Big).$$

The amplitude is **constant** — information lives entirely in the changing
spacing of the zero crossings. Below, the wave bunches up where the message is
high and stretches where it is low; the envelope never moves:

```plot
{"title": "FM waveform: frequency tracks the message, amplitude is constant", "xLabel": "time t", "yLabel": "s(t)", "xRange": [0, 6.28], "yRange": [-1.6, 1.6], "controls": [{"name": "beta", "range": [0, 8], "value": 4, "label": "modulation index β"}], "functions": [{"expr": "cos(12*x + beta*sin(x))", "label": "FM signal", "color": "#2563eb"}, {"expr": "1", "label": "constant envelope", "color": "#dc2626"}]}
```

Two defining quantities:

- **Frequency deviation** $\Delta f = k_f \max|m(t)|$ — the peak swing of $f_i$.
- **Modulation index** $\beta = \dfrac{\Delta f}{f_m}$ (for a tone of frequency
  $f_m$).

Unlike AM, FM's bandwidth is *not* simply $2B$ — the integral spreads energy into
infinitely many sidebands (Bessel functions). The practical estimate is
**Carson's rule**:

$$B_{\mathrm{FM}} \approx 2(\Delta f + f_m) = 2(\beta + 1)f_m.$$

Broadcast FM uses $\Delta f = 75\text{ kHz}$ with $f_m$ up to $15\text{ kHz}$, so
$B \approx 2(75+15) = 180\text{ kHz}$ — far wider than AM. That wide bandwidth is
not waste: in the Advanced track it buys a large SNR improvement.

**Next:** FM's close cousin, PM.
