
# Signals: analog, digital and sampling

Information flows through a mechatronic system as **signals**. An **analog** signal varies continuously in time and amplitude (a thermocouple voltage); a **digital** signal takes discrete values at discrete instants (the bits an ADC produces). The bridge between them is **sampling**: reading the analog value every $T_s$ seconds at rate $f_s=1/T_s$.

The **Nyquist–Shannon theorem** sets the rule: to reconstruct a signal containing frequencies up to $f_{max}$, you must sample faster than $f_s>2f_{max}$. Sample too slowly and high frequencies masquerade as low ones — **aliasing** — which no later processing can undo. The fix is an **anti-aliasing** low-pass filter before the ADC and a comfortable margin, often $f_s\approx 5$–$10\times$ the bandwidth of interest.

```plot
{"title": "Aliasing: a fast sine read too slowly looks slow", "xLabel": "t (s)", "yLabel": "amplitude", "xRange": [0,1], "yRange": [-1.2,1.2], "grid": true, "functions": [{"expr": "sin(2*3.1416*9*x)", "label": "true 9 Hz signal", "color": "#2563eb"}, {"expr": "sin(2*3.1416*1*x)", "label": "1 Hz alias", "color": "#dc2626"}]}
```

```python
import numpy as np
fs = 10.0                  # sampling rate (Hz)
f  = 9.0                   # true signal frequency (Hz)
# A 9 Hz tone sampled at 10 Hz aliases to |f - fs| = 1 Hz
alias = abs(f - round(f/fs)*fs)
print(f"observed frequency = {alias:.1f} Hz")  # -> 1.0 Hz
```

Quantisation adds a second discretisation: an $N$-bit ADC over range $V_{FS}$ has step $q=V_{FS}/2^N$ and contributes noise of about $q/\sqrt{12}$.

**Next:** measuring the world with sensors.
