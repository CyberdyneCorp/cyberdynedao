# Frequency response & passive filters

A **filter** passes some frequencies and blocks others. The simplest is an **RC
low-pass**: a resistor feeding a capacitor. At low frequency the cap is a high
impedance (output = input); at high frequency it shorts the signal to ground
(output drops). The **cutoff frequency** where it's down to $1/\sqrt{2}$
(-3 dB) is

$$f_c = \frac{1}{2\pi R C}.$$

Slide the cutoff:

```plot
{"title": "RC low-pass magnitude response (slide cutoff)", "xLabel": "frequency f (Hz)", "yLabel": "|H|", "xRange": [1, 1000], "yRange": [0, 1.1], "grid": true, "controls": [{"name": "fc", "range": [20, 500], "value": 100, "label": "cutoff fc (Hz)"}], "functions": [{"expr": "1/sqrt(1+(x/fc)^2)", "label": "low-pass |H|"}, {"expr": "(x/fc)/sqrt(1+(x/fc)^2)", "label": "high-pass |H|", "color": "#dc2626"}]}
```

Swap R and C and you get a **high-pass**; cascade or use RLC for **band-pass**
and **band-stop**. Beyond cutoff the response rolls off at **-20 dB/decade** per
order.

```mermaid
flowchart LR
  IN["Vin"] --> R["R"] --> OUT(("Vout")) --> C["C"] --> GND["ground"]
```

```matlab
R = 1.6e3; C = 1e-6;
fc = 1/(2*pi*R*C)                 % ~100 Hz
f  = logspace(0, 4, 500);
H  = 1 ./ (1 + 1j*(f/fc));        % low-pass transfer function
semilogx(f, 20*log10(abs(H)));    % Bode magnitude
```

```python
import numpy as np
R, C = 1.6e3, 1e-6
fc = 1/(2*np.pi*R*C)              # ~100 Hz
f = np.logspace(0, 4, 500)
H = 1/(1 + 1j*(f/fc))            # low-pass
mag_db = 20*np.log10(np.abs(H))
```

> **Practical insight:** passive RC filters are gentle (first order) and load-
> sensitive. When you need a sharp cutoff or gain, you go **active** (op-amps,
> Advanced course). But an RC is often all you need to kill noise on a sensor
> line.

**Next:** simulate transients and resonance yourself.
