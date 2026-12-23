# Reverb, delay & dynamic-range compression

Beyond shaping frequency, audio effects shape **time** and **level**.

**Delay** simply replays the signal later: $y[n] = x[n] + g\,x[n - D]$. A single
short delay is an **echo**; feeding the delayed output back gives repeating
echoes that fade by the feedback gain $g$.

**Reverb** is the dense smear of thousands of reflections in a real room — the
sound of *space*. Digital reverbs build it from networks of delays and all-pass
filters, controlled by **decay time (RT60)**, the time for the tail to drop
$60\,\text{dB}$. It is what makes a dry vocal sound like it is in a hall.

**Dynamic-range compression** tames level instead of frequency. Above a
**threshold** $T$, gain is reduced by a **ratio** $R$, so loud parts are pulled
down and the whole signal can be turned up — more consistent, "louder" audio.
The static curve maps input level to output level: $1\!:\!1$ below $T$, then a
gentler slope $1/R$ above. Drag the ratio:

```plot
{"title": "Compressor static curve (threshold T = 5)", "xLabel": "input level (dB)", "yLabel": "output level (dB)", "xRange": [0, 10], "yRange": [0, 10], "controls": [{"name": "R", "range": [1, 8], "value": 4, "label": "ratio R (x:1)"}], "functions": [{"expr": "x", "label": "below threshold (1:1)", "color": "#94a3b8"}, {"expr": "5 + (x-5)/R", "label": "above threshold (1/R)", "color": "#2563eb"}], "points": [{"x": 5, "y": 5, "label": "threshold", "color": "#dc2626", "size": 7}]}
```

**Attack** and **release** set how fast it reacts. Related cousins: the
**limiter** ($R \to \infty$, brick-wall peak control), the **expander** and the
**noise gate** (which cut *below* a threshold). These are everywhere — broadcast,
mastering, voice processing.

**Next:** how the human voice itself is produced.
