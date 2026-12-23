
# Light and matter: optics for the life sciences

Light interacts with biological matter through absorption, scattering and
emission. Absorption follows the **Beer-Lambert law**, $A = \varepsilon c \ell$,
where the molar absorptivity $\varepsilon$, concentration $c$ and path length
$\ell$ set how much light a sample removes — the basis of every spectrophotometer
and the $A_{260}/A_{280}$ ratio used to assess nucleic-acid purity.

Resolution in light microscopy is bounded by **diffraction**: the Abbe limit is
$d \approx \lambda / (2\,\text{NA})$, about 200 nm for visible light. This wall
motivated **super-resolution** methods (STED, PALM/STORM; Nobel 2014) that beat
it by controlling which molecules emit at a time.

```plot
{"title": "Beer-Lambert: transmitted light vs concentration", "xLabel": "concentration × path (a.u.)", "yLabel": "transmittance I/I0", "xRange": [0, 6], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "I/I0 = 10^(-εcl)", "color": "#dc2626"}]}
```

Transmittance falls exponentially with concentration, so absorbance (its log) is
the linear, useful quantity.

**Next:** fluorescence and the methods built on it.
