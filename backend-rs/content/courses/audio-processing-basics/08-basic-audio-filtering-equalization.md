# Basic audio filtering & equalization

A **filter** boosts or cuts chosen frequency bands; its **frequency response**
$|H(f)|$ is the gain at each frequency. The four staples:

- **Low-pass** — keep lows, remove highs (anti-aliasing, removing hiss).
- **High-pass** — remove rumble and DC.
- **Band-pass** — keep a band (telephone speech ≈ $300\!-\!3400\,\text{Hz}$).
- **Band-stop / notch** — kill one frequency (e.g. $50/60\,\text{Hz}$ mains hum).

A simple first-order low-pass has $|H(f)| = 1/\sqrt{1+(f/f_c)^2}$, flat in the
**passband** and rolling off past the **cutoff** $f_c$. The cutoff is the
$-3\,\text{dB}$ point (half power). Drag $f_c$:

```plot
{"title": "First-order low-pass response |H(f)|", "xLabel": "frequency (rel.)", "yLabel": "gain |H(f)|", "xRange": [0, 10], "yRange": [0, 1.2], "controls": [{"name": "fc", "range": [0.5, 6], "value": 2, "label": "cutoff f_c"}], "functions": [{"expr": "1/sqrt(1+(x/fc)^2)", "label": "|H(f)|", "color": "#2563eb"}], "points": [{"xExpr": "fc", "yExpr": "1/sqrt(2)", "label": "−3 dB cutoff", "color": "#dc2626", "size": 7}]}
```

**Equalization (EQ)** is just a set of these filters in parallel: a graphic EQ
boosts/cuts fixed bands; a parametric EQ lets you pick centre frequency, gain and
**Q** (bandwidth). EQ is how you brighten a dull recording, remove hum, or carve
space for a voice in a mix.

**Next:** where filters sit in the whole audio path.
