
# Spectrophotometry & the Beer-Lambert law

UV-Vis spectrophotometry measures how much light a solution absorbs.
**Transmittance** is $T=I/I_0$ and **absorbance** $A=-\log_{10}T$. The
**Beer-Lambert law** makes absorbance linear in concentration:

$$A=\varepsilon\,b\,c,$$

where $\varepsilon$ is the molar absorptivity (L mol⁻¹ cm⁻¹), $b$ the path
length (cm) and $c$ the molar concentration. Because $A$ is linear in $c$, a
single calibration line converts measured absorbance into concentration:

```plot
{"title": "Beer-Lambert: absorbance vs concentration", "xLabel": "concentration c (mol/L x 1e-4)", "yLabel": "absorbance A", "xRange": [0, 10], "yRange": [0, 2], "grid": true, "functions": [{"expr": "0.18*x", "label": "A = e b c", "color": "#2563eb"}]}
```

The law is only linear at modest $A$ (roughly $A<1$). At high concentration,
analyte association, stray light and polychromatic source effects bend the curve
downward — a real limitation, not noise. You also choose the wavelength of
maximum absorption $\lambda_{\max}$ for best sensitivity and stability.

```mermaid
flowchart LR
  L["Light source"] --> MC["Monochromator (select lambda)"]
  MC --> C["Sample cuvette (path b)"]
  C --> D["Detector (I)"]
  D --> A["A = -log(I/I0)"]
```

**Next:** the theory of chromatographic separation.
