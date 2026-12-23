# Noise & denoising

Real images carry **noise** from the sensor, light and electronics:

- **Gaussian noise** — small additive fluctuations, bell-shaped.
- **Salt-and-pepper (impulse) noise** — scattered pure-black and pure-white pixels.

Different noise wants different filters:

- **Mean (box) filter** — averages a neighbourhood. Cheap, but blurs edges and
  barely helps with salt-and-pepper outliers.
- **Gaussian filter** — a weighted average; good for Gaussian noise, still blurs.
- **Median filter** — replaces each pixel with the **median** of its neighbourhood.
  Non-linear, it crushes salt-and-pepper spikes while keeping edges crisp.

There is always a trade-off: stronger denoising removes more noise but also more
real detail. **Edge-preserving** filters (bilateral, non-local means) win the
balance by averaging only over *similar* nearby pixels. The histogram below shows
why the median beats the mean on outliers — a few extreme values drag the mean but
leave the middle value untouched:

```plot
{"title": "Noise: outliers shift the mean but not the median", "xLabel": "pixel value", "yLabel": "count", "xRange": [0, 255], "yRange": [0, 1.1], "functions": [{"expr": "exp(-(x-120)^2/(2*18^2))", "label": "clean neighbourhood values", "color": "#2563eb"}], "points": [{"x": 5, "y": 0.25, "label": "pepper outlier", "color": "#dc2626", "size": 6}, {"x": 250, "y": 0.25, "label": "salt outlier", "color": "#dc2626", "size": 6}]}
```

**Next:** finding the boundaries — edge detection.
