# Nonlinear effects: SPM, XPM & FWM

At low power a fiber is linear. Push more power (or pack many DWDM channels) and
the glass's refractive index starts to depend on **intensity** (the **Kerr
effect**, $n = n_0 + n_2 I$). This sets an *upper* limit on launch power — the
opposite worry to attenuation:

- **Self-phase modulation (SPM)** — a pulse modulates its *own* phase, broadening
  its spectrum and interacting with dispersion.
- **Cross-phase modulation (XPM)** — one channel's intensity shifts the phase of
  its *neighbours*; a penalty that grows with channel count.
- **Four-wave mixing (FWM)** — three wavelengths beat together to generate new
  tones $f_i + f_j - f_k$ that land on *other* channels as crosstalk. Worst when
  channels are evenly spaced and dispersion is low.

The result is a sweet spot. Too *little* launch power and OSNR/noise dominate
(linear regime); too *much* and nonlinear penalties explode. Total penalty is
U-shaped, and the bottom is the **nonlinear Shannon-limit-like optimum**:

```plot
{"title": "Optimal launch power: noise vs nonlinear penalty", "xLabel": "launch power per channel (dBm)", "yLabel": "performance penalty (dB)", "xRange": [-6, 6], "yRange": [0, 8], "functions": [{"expr": "9/(x+8)", "label": "noise/OSNR penalty (falls)", "color": "#94a3b8"}, {"expr": "0.12*(x+2)^2", "label": "nonlinear penalty (rises)", "color": "#cbd5e1"}, {"expr": "9/(x+8) + 0.12*(x+2)^2", "label": "total penalty", "color": "#2563eb"}], "points": [{"x": 0, "y": 1.7, "label": "optimum launch power", "color": "#dc2626", "size": 6}]}
```

This is why you can't just "turn up the laser": nonlinearity, not loss, is the
final ceiling on a fully loaded DWDM line. Managing dispersion maps and channel
spacing keeps FWM and XPM in check.

**Next:** bringing fiber to homes — passive optical networks.
