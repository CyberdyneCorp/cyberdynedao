# Signals, spectra & bandwidth

Communication starts with a **signal** — a voltage that varies in time, $m(t)$.
The same signal can be viewed two ways: in the **time domain** (how it changes
instant to instant) and the **frequency domain**, or **spectrum** (which sine
waves it is built from). The Fourier transform moves between them.

The **bandwidth** $B$ is the span of frequencies a signal occupies. Speech sits
in roughly $300\text{ Hz}$–$3.4\text{ kHz}$; music up to $\approx 20\text{ kHz}$.
Bandwidth is the currency of communications: it limits how many users a channel
can carry and how fast information can flow.

A pure tone is a single spectral line; richer signals spread out. Below is a
two-tone "message" — drag the second tone's frequency and watch where energy
lands:

```plot
{"title": "A two-tone message and its bandwidth", "xLabel": "time t", "yLabel": "m(t)", "xRange": [0, 6.28], "yRange": [-2.2, 2.2], "controls": [{"name": "f2", "range": [1, 6], "value": 3, "step": 1, "label": "second tone (× base freq)"}], "functions": [{"expr": "sin(x) + 0.8*sin(f2*x)", "label": "m(t) = sin(t) + 0.8 sin(f2·t)", "color": "#2563eb"}]}
```

Two ideas carry through the whole course:

- A signal of bandwidth $B$ needs at least $B$ of spectrum to be sent faithfully.
- **Baseband** signals (centred at $0\text{ Hz}$) can't travel far as radio; we
  must shift them up to a **carrier** frequency. That shift is **modulation**.

**Next:** the block diagram of a complete communication system.
