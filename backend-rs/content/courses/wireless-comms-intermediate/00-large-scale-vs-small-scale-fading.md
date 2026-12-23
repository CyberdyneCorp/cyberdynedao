# Large-scale vs small-scale fading

A received signal's strength varies on **two scales** at once.

- **Large-scale fading** — the slow trend as you move tens or hundreds of metres:
  average path loss plus **shadowing** (buildings, hills) that adds a slow,
  log-normal wobble. This sets *coverage*.
- **Small-scale fading** — fast, deep dips over fractions of a wavelength, caused
  by **multipath** waves adding constructively or destructively. This sets
  *link reliability* moment to moment.

The plot sketches received power versus position: a smooth large-scale trend with
fast small-scale ripples riding on it:

```plot
{"title": "Two scales of fading vs position", "xLabel": "distance (wavelengths)", "yLabel": "relative power", "xRange": [0, 12], "yRange": [0, 1.4], "functions": [{"expr": "exp(-x/10)", "label": "large-scale trend", "color": "#94a3b8"}, {"expr": "exp(-x/10)*(0.75 + 0.45*sin(6*x)*cos(2.3*x))", "label": "with small-scale fading", "color": "#2563eb"}]}
```

A receiver might sit in a fade so deep the link drops even though the *average*
power is fine — which is exactly why we later add **diversity**. Distinguishing
the two scales lets engineers attack each with the right tool: more transmit
power and better siting for large-scale, diversity and coding for small-scale.

**Next:** the mechanism behind small-scale fading — multipath.
