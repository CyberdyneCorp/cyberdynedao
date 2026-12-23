
# Spectroscopy and structure determination

You rarely *see* a molecule; you infer it from how it interacts with radiation.
The four workhorses:

- **NMR (nuclear magnetic resonance):** the most powerful. ¹H and ¹³C nuclei
  resonate at frequencies (chemical shifts, in ppm) set by their electronic
  environment; **integration** counts protons, **multiplicity** (n+1 rule)
  reveals neighbours, and 2D methods (COSY, HSQC, HMBC) map connectivity.
- **Infrared (IR):** vibrational frequencies fingerprint functional groups — a
  sharp O–H near 3300, a strong C=O near 1700 cm⁻¹.
- **Mass spectrometry (MS):** the molecular ion gives the mass; high-resolution
  MS gives the molecular formula, and fragmentation patterns map the skeleton.
- **UV–Vis:** electronic transitions probe conjugation.

NMR chemical shift increases with deshielding (nearby electronegative atoms);
more conjugation in UV–Vis shifts absorption to longer wavelength
(bathochromic). Absorbance itself follows the **Beer–Lambert law**, linear in
concentration, $A = \varepsilon\,\ell\,c$:

```plot
{"title": "Beer-Lambert law: absorbance vs concentration", "xLabel": "concentration c (relative)", "yLabel": "absorbance A", "xRange": [0, 10], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "0.1*x", "label": "A = εℓc", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  X["Unknown compound"] --> MS["MS: mass + formula"]
  X --> IR["IR: functional groups"]
  X --> NMR["NMR: connectivity (1D + 2D)"]
  MS --> STR["Assembled structure"]
  IR --> STR
  NMR --> STR
```

**Next:** computation and machine learning in modern organic chemistry.
