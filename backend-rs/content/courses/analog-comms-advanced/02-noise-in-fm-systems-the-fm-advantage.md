# Noise in FM systems & the FM advantage

FM's wide bandwidth pays off in noise. Because information is in the *frequency*,
the FM demodulator (a discriminator) differentiates the phase — and
differentiation **suppresses low-frequency noise** while the constant-envelope
limiter strips amplitude noise entirely. The result is the **FM advantage**:
above threshold the output SNR is

$$\mathrm{SNR}_o \approx 3\beta^2(\beta+1)\,\mathrm{SNR}_c
\;\;\propto\;\; \beta^2\,\mathrm{SNR}_c.$$

Output SNR grows with the **square** of the modulation index $\beta$ — spend more
bandwidth (larger $\Delta f$, larger $\beta$) and you buy a quadratic SNR gain.
This is FM's defining trade: **bandwidth for SNR**, exactly what AM cannot do.

```plot
{"title": "FM advantage: output SNR gain ≈ 10·log10(3·β²·(β+1)) over baseband", "xLabel": "modulation index β", "yLabel": "SNR gain (dB)", "xRange": [1, 8], "yRange": [0, 35], "functions": [{"expr": "10*log10(3*x^2*(x+1))", "label": "FM gain (dB) ∝ β² (above threshold)", "color": "#2563eb"}], "points": [{"x": 2, "y": 15.6, "label": "β=2", "color": "#94a3b8", "size": 6}, {"x": 5, "y": 26.5, "label": "β=5 (broadcast FM)", "color": "#dc2626", "size": 7}]}
```

But there is no free lunch: FM has its **own threshold**, and a sharper one. Below
about $10\text{ dB}$ channel SNR the discriminator produces sudden **clicks** as
noise spikes overwhelm the carrier, and the advantage evaporates. There is also
the **capture effect**: when two FM signals share a channel, the stronger one is
demodulated and the weaker is almost entirely suppressed — why FM reception
"locks on" to the nearest station rather than mixing two like AM does.

**Next:** squeezing even more SNR with pre-emphasis.
