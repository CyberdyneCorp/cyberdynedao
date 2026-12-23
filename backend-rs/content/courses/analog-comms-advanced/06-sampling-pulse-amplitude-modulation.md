# Sampling & pulse-amplitude modulation

To digitize a signal we first **sample** it — measure its amplitude at regular
instants $T_s = 1/f_s$ apart. The **Nyquist sampling theorem** is the cornerstone:

$$f_s \ge 2B,$$

a signal of bandwidth $B$ can be reconstructed *exactly* from samples taken at or
above twice $B$. Sample too slowly and high frequencies masquerade as low ones —
**aliasing** — irreversibly corrupting the signal (hence an **anti-alias filter**
before sampling). Below, the dots are samples of a tone; too few per cycle and the
eye is fooled into seeing a slower wave:

```plot
{"title": "Sampling a tone: enough samples per cycle to avoid aliasing", "xLabel": "time t", "yLabel": "amplitude", "xRange": [0, 6.28], "yRange": [-1.4, 1.4], "functions": [{"expr": "sin(3*x)", "label": "signal (3 cycles)", "color": "#2563eb"}], "points": [{"x": 0, "y": 0, "color": "#dc2626", "size": 6}, {"x": 0.785, "y": 0.924, "color": "#dc2626", "size": 6}, {"x": 1.571, "y": 0.707, "color": "#dc2626", "size": 6}, {"x": 2.356, "y": -0.383, "color": "#dc2626", "size": 6}, {"x": 3.14, "y": -0.99, "color": "#dc2626", "size": 6}, {"x": 3.927, "y": -0.131, "color": "#dc2626", "size": 6}, {"x": 4.712, "y": 0.895, "color": "#dc2626", "size": 6}, {"x": 5.498, "y": 0.546, "color": "#dc2626", "size": 6}]}
```

The samples themselves are the basis of **pulse-amplitude modulation (PAM)**: a
train of pulses whose *heights* equal the sample values. PAM is still analog (the
heights are continuous) but it is **discrete in time** — the crucial first step
that lets many signals share a channel by **interleaving** their pulses, and the
direct precursor to fully digital encoding.

```mermaid
flowchart LR
  ANALOG["analog m(t)"] --> AAF["anti-alias LPF (cut above fs/2)"]
  AAF --> SH["sample & hold @ fs ≥ 2B"]
  SH --> PAM["PAM pulse train (heights = samples)"]
```

**Next:** turn those heights into bits — PCM.
