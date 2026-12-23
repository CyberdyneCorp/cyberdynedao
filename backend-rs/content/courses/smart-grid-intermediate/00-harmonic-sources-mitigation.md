# Harmonic sources & mitigation

Harmonics come from **non-linear loads** that draw non-sinusoidal current. The
classic culprits and their signature harmonics:

- **6-pulse rectifiers / VFDs** → 5th, 7th, 11th, 13th (orders $6k\pm 1$).
- **Single-phase switch-mode supplies / LED drivers** → strong **3rd** harmonic,
  which adds up in the neutral of a three-phase system.
- **Arc furnaces, welders** → broadband, time-varying harmonics.

Distorted current flowing through line impedance distorts the voltage everyone
shares. Mitigation:

- **Passive filters** — an LC branch tuned to short-circuit one harmonic (e.g. a
  5th-harmonic trap). Cheap, but tuned to a single frequency and can resonate with
  the grid.
- **Active power filters (APF)** — measure the distorted current and *inject the
  opposite* harmonic current in real time, cancelling it. Flexible, handles many
  orders, but costs more.
- **Phase-shifting transformers / 12-pulse** — cancel low-order harmonics at the
  source.

A distorted current and the active filter's injected cancellation signal are
mirror images — add them and the result is clean:

```plot
{"title": "Active filter injects the inverse harmonic to cancel distortion", "xLabel": "time (rad)", "yLabel": "current (pu)", "xRange": [0, 12.6], "yRange": [-1, 1], "grid": true, "functions": [{"expr": "0.3*sin(3*x)+0.2*sin(5*x)", "label": "harmonic content", "color": "#dc2626"}, {"expr": "-(0.3*sin(3*x)+0.2*sin(5*x))", "label": "filter injection", "color": "#16a34a"}]}
```

**Next:** the slower voltage problems — regulation, flicker and unbalance.
