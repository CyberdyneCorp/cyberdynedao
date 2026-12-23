# Mixers: conversion gain & image

A **mixer** multiplies the RF signal by a **local oscillator (LO)** to translate
it in frequency. Multiplication of two sinusoids produces sum and difference
tones:

$$\cos(\omega_{\text{RF}}t)\cos(\omega_{\text{LO}}t) =
\tfrac12\cos(\omega_{\text{RF}}-\omega_{\text{LO}})t + \tfrac12\cos(\omega_{\text{RF}}+\omega_{\text{LO}})t.$$

A receiver keeps the **difference** (down-conversion to the IF); a transmitter
keeps a sum/difference to up-convert.

Key metrics:

- **Conversion gain** — IF output over RF input (active mixers can have gain;
  passive ones have loss but better linearity).
- **Linearity (IP3)** and **noise** — mixers are typically the linearity
  bottleneck and a noise contributor.
- **Port isolation** — LO leaking to RF/IF causes DC offsets and self-mixing.

The **image problem**: *two* RF frequencies, $f_{\text{LO}} \pm f_{\text{IF}}$, both
land on the same IF. The wanted signal and an unwanted **image** $2 f_{\text{IF}}$
away fold together — so you must reject the image *before* mixing (filter) or
*by* mixing (image-reject mixer / Hartley / Weaver).

```mermaid
flowchart LR
  RF["RF in"] --> MUL["× (multiplier core)"]
  LO["LO at f_LO"] --> MUL
  MUL --> IF["IF = |f_RF − f_LO|"]
  IMG["image at f_LO∓f_IF (must reject!)"] -. folds onto .-> IF
```

The plot shows wanted and image bands straddling the LO; both map to the same IF.

```plot
{"title": "Mixing: wanted and image both fold to the IF", "xLabel": "frequency (GHz)", "yLabel": "relative level", "xRange": [1.5, 3.5], "yRange": [0, 1.1], "functions": [{"expr": "exp(-40*(x-2.6)^2)", "label": "wanted (f_LO + f_IF)", "color": "#2563eb"}, {"expr": "0.7*exp(-40*(x-2.2)^2)", "label": "image (f_LO − f_IF)", "color": "#dc2626"}], "points": [{"x": 2.4, "y": 0, "label": "LO = 2.4 GHz", "color": "#16a34a", "size": 6}]}
```

**Next:** where the LO comes from — RF oscillators.
