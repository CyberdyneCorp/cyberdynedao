# Intensity transforms & gamma

An **intensity (point) transform** maps each pixel's value through a function
$s = T(r)$ — independent of its neighbours. A few essentials:

- **Negative** $s = 255 - r$ — invert (useful for film/medical images).
- **Contrast stretch** — spread a narrow range of values over the full $[0,255]$.
- **Gamma / power law** $s = 255\,(r/255)^{\gamma}$ — brighten ($\gamma<1$) or
  darken ($\gamma>1$) the mid-tones. Displays apply gamma to match the eye's
  roughly logarithmic response to light.

Slide $\gamma$ and watch the transfer curve bend. $\gamma = 1$ is the identity
(straight line); $\gamma < 1$ lifts shadows, $\gamma > 1$ deepens them:

```plot
{"title": "Gamma transfer curve s = (r/255)^γ × 255", "xLabel": "input r", "yLabel": "output s", "xRange": [0, 255], "yRange": [0, 255], "controls": [{"name": "g", "range": [0.3, 3], "value": 0.5, "label": "gamma γ"}], "functions": [{"expr": "255*(x/255)^g", "label": "s = T(r)", "color": "#2563eb"}, {"expr": "x", "label": "identity (γ=1)", "color": "#94a3b8"}]}
```

Because the transform is just a **lookup table** over 256 entries, point
operations are extremely fast — they run once per distinct value, not per pixel.

**Next:** reading and reshaping the histogram.
