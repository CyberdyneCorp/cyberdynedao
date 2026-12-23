# Antennas, beamwidth & angular resolution

The antenna focuses transmitted power into a **beam** and, on receive, listens
preferentially in that direction. A larger aperture makes a narrower, higher-gain
beam. For an aperture of width $D$ at wavelength $\lambda$, the half-power
**beamwidth** is roughly

$$\theta_{3\text{dB}} \approx \frac{\lambda}{D}\ \text{(radians)}.$$

Narrower beams resolve angle better but cover the search volume more slowly — the
classic radar trade between resolution and coverage rate. Beamwidth narrows as
the aperture grows:

```plot
{"title": "Beamwidth narrows as aperture grows (θ ≈ λ/D)", "xLabel": "aperture D (wavelengths)", "yLabel": "beamwidth (degrees)", "xRange": [2, 40], "yRange": [0, 30], "functions": [{"expr": "57.3/x", "label": "θ ≈ 57.3 / (D/λ)  deg", "color": "#2563eb"}], "points": [{"x": 10, "y": 5.73, "label": "D = 10λ → ~5.7°", "color": "#16a34a", "size": 7}, {"x": 30, "y": 1.91, "label": "D = 30λ → ~1.9°", "color": "#dc2626", "size": 7}]}
```

Two targets at the same range are **angularly resolved** only if they fall in
separate beam positions — their cross-range separation must exceed about
$R\,\theta_{3\text{dB}}$, which *grows with range*. That is why a radar's
cross-range resolution is poor at long range, and why synthetic aperture radar
(Advanced course) was invented to beat the aperture limit.

The antenna pattern also has **sidelobes** — weaker lobes off the main beam — that
can let strong off-axis targets or clutter leak in. Tapering the aperture
illumination lowers sidelobes at the cost of a slightly wider main beam.

**Next:** the decibel bookkeeping that ties power, gain and noise together.
