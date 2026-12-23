# Linearity: 1-dB compression & IP3

Amplifiers are linear only for small signals. Push them harder and gain
**compresses**, then they distort. Two figures of merit capture this.

**1-dB compression point** ($P_{1\text{dB}}$): the input (or output) level at which
gain has dropped $1\,\text{dB}$ below its small-signal value. It marks the top of
the usable range. Below, the ideal line is straight; the real output bends away
and crosses the $1\,\text{dB}$-below line.

```plot
{"title": "Gain compression: the 1-dB compression point", "xLabel": "input power (dBm, qualitative)", "yLabel": "output power (dBm)", "xRange": [-30, 5], "yRange": [-20, 25], "functions": [{"expr": "x + 20", "label": "ideal (linear)", "color": "#94a3b8"}, {"expr": "x + 20 - 0.02*(x+30)^2", "label": "real output", "color": "#2563eb"}], "points": [{"x": -5, "y": 1, "label": "≈ P_1dB", "color": "#dc2626", "size": 7}]}
```

**Third-order intercept (IP3)**: with two close tones, third-order mixing creates
**intermodulation** products at $2f_1 - f_2$ and $2f_2 - f_1$ — right in the band,
impossible to filter. The fundamental rises $1\,\text{dB/dB}$ while the IM3
products rise $3\,\text{dB/dB}$; extrapolate until they meet — that (fictional)
crossing is the **IP3**. Higher IP3 = more linear.

```plot
{"title": "IP3: fundamental (slope 1) vs IM3 (slope 3) intercept", "xLabel": "input power (dBm)", "yLabel": "output power (dBm)", "xRange": [-40, 15], "yRange": [-90, 25], "functions": [{"expr": "x + 15", "label": "fundamental (slope 1)", "color": "#2563eb"}, {"expr": "3*x + 15", "label": "IM3 product (slope 3)", "color": "#dc2626"}], "points": [{"x": 0, "y": 15, "label": "IP3 (extrapolated)", "color": "#16a34a", "size": 7}]}
```

Rule of thumb: $\text{IP3} \approx P_{1\text{dB}} + 10\,\text{dB}$. For a cascade the
*inverse* IP3 powers add (referred to input) — and unlike noise, **later high-gain
stages tend to dominate linearity**. Noise and linearity pull in opposite
directions; balancing them is the heart of RX design.

**Next:** the block that must be both quiet and matched — the LNA.
