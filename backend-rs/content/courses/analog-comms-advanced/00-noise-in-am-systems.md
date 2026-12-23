# Noise in AM systems

Now we quantify how AM handles channel noise. Define the **channel
signal-to-noise ratio** as the received signal power over the noise in the
message bandwidth, $\mathrm{SNR}_c = S_R / (N_0 B)$. The figure of merit is the
**output SNR** after demodulation, and the ratio
$\mathrm{SNR}_o / \mathrm{SNR}_c$ is the modulation's **detection gain**.

For **DSB-SC / SSB with coherent detection**, the math works out to detection
gain $= 1$ (DSB) — the scheme neither helps nor hurts. **Envelope-detected AM**
is worse, for two reasons: power wasted in the carrier, and a **threshold
effect**. At high SNR the envelope detector behaves linearly; but once noise
becomes comparable to the carrier, the recovered signal collapses abruptly rather
than degrading gracefully:

```plot
{"title": "AM threshold: output SNR collapses below ~10 dB input", "xLabel": "input SNR (dB)", "yLabel": "output SNR (dB)", "xRange": [0, 25], "yRange": [-5, 25], "functions": [{"expr": "x - 4.8", "label": "linear region (above threshold)", "color": "#2563eb"}, {"expr": "(x - 4.8) - 18*exp(-(x-2)*0.6)", "label": "actual (threshold knee near 10 dB)", "color": "#dc2626"}], "points": [{"x": 10, "y": 5.2, "label": "threshold", "color": "#16a34a", "size": 7}]}
```

Above threshold, output SNR tracks input linearly; below it, the curve falls off
a cliff. Broadcast AM lives comfortably above threshold for local stations but
suffers on weak distant signals — the familiar fade into hiss and crackle.

The lesson: AM's noise performance is, at best, no better than baseband, and its
envelope detector adds a threshold. To do *better* than baseband we need FM.

**Next:** why FM beats AM in noise.
