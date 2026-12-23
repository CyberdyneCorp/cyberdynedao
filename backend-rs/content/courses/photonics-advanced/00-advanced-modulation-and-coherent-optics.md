# Advanced modulation and coherent optics

On-off keying wastes most of light's information capacity. Modern high-speed
links encode bits in the **amplitude AND phase** of the optical carrier and
recover them with **coherent detection** plus digital signal processing - exactly
the techniques that built wireless and now run optical backbones.

## QAM on light

**Quadrature amplitude modulation (QAM)** places symbols on a 2D
**constellation** of in-phase ($I$) and quadrature ($Q$) components. Each point is
several bits: QPSK carries 2 bits/symbol, 16-QAM carries 4, 64-QAM carries 6.
Light has two independent **polarizations**, so polarization-multiplexed QAM
doubles it again. A 16-QAM constellation is a 4x4 grid of symbols:

```plot
{"title": "16-QAM constellation (each point = 4 bits)", "xLabel": "in-phase I", "yLabel": "quadrature Q", "xRange": [-4, 4], "yRange": [-4, 4], "grid": true, "points": [{"x": -3, "y": -3, "color": "#2563eb", "size": 7}, {"x": -3, "y": -1, "color": "#2563eb", "size": 7}, {"x": -3, "y": 1, "color": "#2563eb", "size": 7}, {"x": -3, "y": 3, "color": "#2563eb", "size": 7}, {"x": -1, "y": -3, "color": "#2563eb", "size": 7}, {"x": -1, "y": -1, "color": "#2563eb", "size": 7}, {"x": -1, "y": 1, "color": "#2563eb", "size": 7}, {"x": -1, "y": 3, "color": "#2563eb", "size": 7}, {"x": 1, "y": -3, "color": "#2563eb", "size": 7}, {"x": 1, "y": -1, "color": "#2563eb", "size": 7}, {"x": 1, "y": 1, "color": "#2563eb", "size": 7}, {"x": 1, "y": 3, "color": "#2563eb", "size": 7}, {"x": 3, "y": -3, "color": "#2563eb", "size": 7}, {"x": 3, "y": -1, "color": "#2563eb", "size": 7}, {"x": 3, "y": 1, "color": "#2563eb", "size": 7}, {"x": 3, "y": 3, "color": "#2563eb", "size": 7}]}
```

## Coherent detection

Instead of just measuring power, a **coherent receiver** mixes the incoming light
with a **local-oscillator laser**. The beat between them recovers both amplitude
and phase (the full $I$ and $Q$), giving far more sensitivity and information than
direct detection. Press Play to trace the optical carrier whose phase carries one
symbol:

```plot
{"title": "Phase-modulated optical carrier (animated): a symbol's phase", "xLabel": "time", "yLabel": "field amplitude", "xRange": [0, 12], "yRange": [-1.3, 1.3], "grid": true, "controls": [{"name": "phi", "range": [0, 6.2832], "value": 1.5, "label": "symbol phase phi (rad)"}], "animate": {"param": "t", "range": [0, 12], "label": "time"}, "functions": [{"expr": "cos(3*x + phi)", "label": "E(t) = cos(wt + phi)"}], "points": [{"xExpr": "t", "yExpr": "cos(3*t + phi)", "label": "now", "color": "#dc2626", "size": 6, "trail": true}]}
```

## DSP cleans up the rest

Once digitized, **DSP** undoes the impairments that used to need exotic optics:
it compensates **chromatic and polarization-mode dispersion**, tracks laser phase
noise, and equalizes the channel - all in software. This is why a single fiber
now carries hundreds of gigabits per wavelength.

```matlab
bits_per_symbol = log2(16);       % 16-QAM -> 4 bits/symbol
symbol_rate = 64e9;               % 64 Gbaud
pol = 2;                          % two polarizations
rate = bits_per_symbol*symbol_rate*pol;   % ~512 Gb/s per wavelength
```

```python
import numpy as np
bits_per_symbol = np.log2(16)     # 16-QAM
symbol_rate = 64e9                # 64 Gbaud
pol = 2                           # two polarizations
rate = bits_per_symbol*symbol_rate*pol    # ~512 Gb/s per wavelength
```

> **Real-world hook:** every modern long-haul and subsea cable uses coherent
> QAM with DSP - the same constellation math as 5G and Wi-Fi, but on light.
> Upgrading a route is now often a transceiver swap, not new fiber.

**Next:** packing many such channels and switching them - optical networking.
