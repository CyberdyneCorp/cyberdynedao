# Spatial filtering & convolution

Point transforms ignore neighbours; **spatial filtering** slides a small **kernel**
(mask) over the image and replaces each pixel with a weighted sum of the pixels
under it. That operation is **convolution**:

$$g(x,y) = \sum_{i}\sum_{j} h(i,j)\, f(x-i,\, y-j).$$

The kernel $h$ decides the effect:

- **Smoothing / blur** — a box or **Gaussian** kernel (all-positive weights summing
  to 1) averages neighbours, suppressing detail and noise (a **low-pass** filter).
- **Sharpening** — subtract a blurred copy (unsharp masking) or apply a Laplacian;
  these boost edges (a **high-pass** filter) and can have negative weights.

Below is a 1-D slice of a Gaussian smoothing kernel — widen it ($\sigma$) and the
filter averages over more neighbours, blurring more aggressively:

```plot
{"title": "1-D Gaussian smoothing kernel (wider σ = more blur)", "xLabel": "offset from centre (pixels)", "yLabel": "weight", "xRange": [-6, 6], "yRange": [0, 0.6], "controls": [{"name": "s", "range": [0.6, 3], "value": 1, "label": "sigma σ"}], "functions": [{"expr": "exp(-x^2/(2*s^2))/(s*sqrt(2*pi))", "label": "h(x)", "color": "#2563eb"}]}
```

Watch the **borders** (pad by zero, replicate or reflect) and note that a 2-D
Gaussian is **separable** — one horizontal pass then one vertical pass — which is
far cheaper than a full 2-D convolution.

**Next:** noise and how to remove it.
