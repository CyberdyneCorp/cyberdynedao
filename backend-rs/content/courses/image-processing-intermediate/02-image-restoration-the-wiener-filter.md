# Image restoration & the Wiener filter

**Restoration** tries to *recover* the original from a known degradation, unlike
enhancement which just makes images *look* better. The standard model is

$$g = h * f + n,$$

a true image $f$ blurred by a known point-spread function $h$ (motion, defocus)
plus additive **noise** $n$.

Naively dividing the spectra ($\hat F = G/H$, **inverse filtering**) explodes
wherever $H$ is near zero — it amplifies noise catastrophically. The **Wiener
filter** balances deblurring against noise using the signal-to-noise ratio:

$$\hat F(u,v) = \frac{H^*(u,v)}{|H(u,v)|^2 + K}\, G(u,v),$$

where $K$ approximates the noise-to-signal power ratio. The plot shows the Wiener
gain vs the unstable inverse: where the blur kills a frequency ($H$ small), the
inverse blows up while Wiener gently rolls off instead:

```plot
{"title": "Wiener gain stays bounded where the inverse filter explodes", "xLabel": "blur response H at this frequency", "yLabel": "restoration gain", "xRange": [0.02, 1], "yRange": [0, 12], "controls": [{"name": "K", "range": [0.001, 0.2], "value": 0.02, "label": "noise/signal K"}], "functions": [{"expr": "1/x", "label": "inverse filter 1/H", "color": "#dc2626"}, {"expr": "x/(x^2+K)", "label": "Wiener gain", "color": "#2563eb"}]}
```

Restoration powers astronomy, microscopy and forensics; modern methods replace the
hand-built prior with learned ones, but the degradation model is the same.

**Next:** shape-based processing — morphology.
