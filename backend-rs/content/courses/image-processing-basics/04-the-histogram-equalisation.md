# The histogram & equalisation

The **histogram** counts how many pixels have each intensity. Its shape tells you
a lot: a dark image piles up near 0, a washed-out one near 255, a low-contrast one
crowds into a narrow band.

**Histogram equalisation** spreads those values out to use the full range. The
trick: use the image's own **cumulative distribution function** (CDF) as the
transform, $s = T(r) = (L-1)\,\text{CDF}(r)$. Wherever pixels are crowded, the CDF
is steep, so it pushes them apart — flattening the histogram and boosting contrast.

Below is a CDF used as an equalisation transfer curve: its steep middle (where
most pixels live) stretches the mid-tones across the output range:

```plot
{"title": "Equalisation: the CDF becomes the transfer curve", "xLabel": "input intensity r", "yLabel": "output s = (L-1)·CDF(r)", "xRange": [0, 255], "yRange": [0, 255], "functions": [{"expr": "255/(1+exp(-(x-128)/28))", "label": "CDF transfer curve", "color": "#2563eb"}, {"expr": "x", "label": "no change", "color": "#94a3b8"}]}
```

Global equalisation can over-amplify noise, so practitioners use **CLAHE**
(contrast-limited, adaptive, tile-by-tile) to equalise locally with a clip limit.

**Next:** operating on neighbourhoods with spatial filters.
