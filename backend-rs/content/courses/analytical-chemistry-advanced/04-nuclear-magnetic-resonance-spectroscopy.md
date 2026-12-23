
# Nuclear magnetic resonance spectroscopy

**NMR** probes nuclei with spin (¹H, ¹³C, ³¹P) placed in a strong magnetic field
$B_0$. The field splits spin states by an energy gap that sets the **Larmor
frequency**:

$$\nu = \frac{\gamma}{2\pi}\,B_0,$$

where $\gamma$ is the nucleus's gyromagnetic ratio. A radio-frequency pulse tips
the magnetisation; as it relaxes it induces a decaying signal, the **free
induction decay (FID)**, whose Fourier transform is the spectrum. The FID is an
exponentially damped oscillation:

```plot
{"title": "Free induction decay (FID) envelope", "xLabel": "time (arb.)", "yLabel": "signal", "xRange": [0, 10], "yRange": [-1.1, 1.1], "grid": true, "functions": [{"expr": "exp(-0.5*x)*cos(4*x)", "label": "damped FID", "color": "#2563eb"}]}
```

The diagnostic axis is the **chemical shift** $\delta$ (ppm), the resonance
frequency relative to a reference, normalised by spectrometer frequency so it is
field-independent. Shift reports the electronic environment; **spin-spin
coupling** ($J$, in Hz) splits peaks and reveals neighbouring nuclei; and peak
**integral** is proportional to the number of equivalent nuclei.

```mermaid
flowchart LR
  B0["Static field B0"] --> RF["RF pulse"]
  RF --> FID["Acquire FID"]
  FID --> FT["Fourier transform"]
  FT --> SPEC["Spectrum: shift, coupling, integral"]
```

NMR is inherently **quantitative** and nondestructive — a single calibrated
internal standard turns integrals into absolute concentrations (qNMR), and 2D
experiments (COSY, HSQC) resolve crowded biological mixtures.

**Next:** how these platforms generate omics data.
