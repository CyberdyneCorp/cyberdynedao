
# Histograms & kernel density

A histogram counts observations into bins, but the **bin width $h$** controls the
story: too wide oversmooths and hides modes; too narrow turns noise into spikes.
Common rules pick $h$ from the data — **Sturges** ($k=\lceil\log_2 n\rceil+1$
bins) assumes roughness near Normal, while **Freedman–Diaconis**
$h = 2\,\mathrm{IQR}\,n^{-1/3}$ is robust to outliers and usually preferred.

**Kernel density estimation (KDE)** removes the arbitrary bin *edges* by placing
a smooth kernel $K$ at each point:

$$\hat f(x) = \frac{1}{n h}\sum_{i=1}^{n} K\!\left(\frac{x - x_i}{h}\right)$$

Now the **bandwidth $h$** plays the role of bin width: it is the bias–variance
knob. Silverman's rule of thumb, $h \approx 1.06\,\hat\sigma\,n^{-1/5}$, is a
reasonable default for roughly Normal data but oversmooths multimodal
distributions.

```plot
{"title": "A Gaussian kernel (one data point)", "xLabel": "x", "yLabel": "Density", "xRange": [0, 10], "yRange": [0, 0.5], "grid": true, "functions": [{"expr": "exp(-(x-5)^2/2)/sqrt(2*3.14159)", "label": "K centred at 5", "color": "#2563eb"}]}
```

A frequent error is letting a KDE spill below a hard physical bound — densities
of concentrations or counts must not extend past zero; reflect the data at the
boundary or use a log scale instead.

**Next:** scatterplots, overplotting and uncertainty.
