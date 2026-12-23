# Segmentation: thresholding, region growing & watershed

**Segmentation** partitions an image into meaningful regions (object vs background,
or several objects). Three workhorse families:

- **Thresholding** — pick a value $T$ and label pixels above/below it. **Otsu's
  method** chooses $T$ automatically by finding the split that **minimises the
  within-class variance** of the two groups (equivalently, maximises the
  between-class variance) — it works beautifully when the histogram is bimodal.
- **Region growing** — start from seed pixels and absorb neighbours that are
  similar (in intensity or colour) until a threshold stops the growth. Region
  splitting/merging is the top-down cousin.
- **Watershed** — treat intensity as terrain; "flood" from minima and build dams
  where basins meet. Powerful for touching objects, but prone to **over-segmentation**
  unless guided by markers.

Otsu sits at the **valley between the two peaks** of a bimodal histogram — the
threshold that best separates dark background from a bright object:

```plot
{"title": "Otsu threshold sits in the valley of a bimodal histogram", "xLabel": "intensity", "yLabel": "count", "xRange": [0, 255], "yRange": [0, 1.1], "functions": [{"expr": "exp(-(x-70)^2/(2*22^2)) + 0.9*exp(-(x-185)^2/(2*20^2))", "label": "histogram (two classes)", "color": "#2563eb"}], "points": [{"x": 128, "y": 0, "label": "Otsu threshold T", "color": "#dc2626", "size": 7}]}
```

Modern pipelines fold these ideas into learned segmentation (U-Net, Mask R-CNN),
but classical methods remain fast, label-free baselines.

**Next:** finding distinctive points — feature detection.
