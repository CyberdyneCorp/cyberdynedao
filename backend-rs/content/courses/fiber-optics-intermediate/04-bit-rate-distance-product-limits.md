# Bit rate × distance product & limits

Two ceilings cap a link:

1. **Loss-limited** — the power budget runs out (previous lesson).
2. **Dispersion-limited** — pulses spread until they overlap.

For the second, a useful rule is the **bit-rate*distance product**: roughly,
the broadening $\Delta t$ must stay below a fraction of the bit period $1/B$.
For chromatic dispersion this gives a hyperbolic limit — **doubling the bit rate
halves the reach**:

$$B \cdot L \lesssim \frac{1}{4\,|D|\,\Delta\lambda} \quad\Rightarrow\quad L_{\max} \propto \frac{1}{B}.$$

That single product — Gb/s × km — lets you compare systems at a glance. Below,
the dispersion-limited reach falls as $1/B$; the horizontal line is a fixed
loss-limited reach. The *lower* of the two curves wins at each bit rate:

```plot
{"title": "Reach vs bit rate: dispersion vs loss limit", "xLabel": "bit rate B (Gb/s)", "yLabel": "max reach L (km)", "xRange": [1, 40], "yRange": [0, 160], "functions": [{"expr": "1600/x", "label": "dispersion-limited (∝ 1/B)", "color": "#2563eb"}, {"expr": "100", "label": "loss-limited (fixed)", "color": "#dc2626"}], "points": [{"x": 16, "y": 100, "label": "crossover: limit switches", "color": "#16a34a", "size": 6}]}
```

Below the crossover the link is loss-limited (add amplifiers); above it the link
is dispersion-limited (use lower-$D$ fiber, dispersion compensation, or narrower
sources). Coherent systems (Advanced) sidestep this by undoing dispersion in DSP.

**Next:** how the bits are actually impressed on the light.
