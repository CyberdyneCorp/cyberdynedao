# Quantization, resolution & quantization noise

Sampling discretises *time*; **quantization** discretises *amplitude*. An
$N$-bit converter maps the input onto $2^N$ levels. Over a full-scale range
$V_{FS}$ the step between levels — one **LSB** (least-significant bit) — is

$$\Delta = \frac{V_{FS}}{2^N}.$$

Each sample is rounded to the nearest level, so the digital output is a
**staircase** approximation of the smooth input:

```plot
{"title": "Quantization staircase: a ramp rounded to discrete levels", "xLabel": "input (volts)", "yLabel": "output code (volts)", "xRange": [0, 8], "yRange": [0, 8], "functions": [{"expr": "x", "label": "ideal (continuous)", "color": "#94a3b8"}, {"expr": "floor(x)+0.5", "label": "quantized output", "color": "#2563eb"}]}
```

The rounding error $e = x - x_q$ lives in $[-\Delta/2, +\Delta/2]$. Treated as
uniform noise, it has power $\sigma_e^2 = \Delta^2/12$. For a full-scale sine the
best-case **signal-to-quantization-noise ratio** is

$$\mathrm{SQNR} \approx 6.02\,N + 1.76 \ \text{dB}.$$

The headline rule: **each extra bit buys about 6 dB** of dynamic range. A 16-bit
audio converter therefore reaches roughly 98 dB.

**Next:** building the converter that turns codes back into voltages — the DAC.
