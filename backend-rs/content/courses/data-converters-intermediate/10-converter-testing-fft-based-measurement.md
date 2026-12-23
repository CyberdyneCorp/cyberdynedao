# Converter testing & FFT-based measurement

You verify a converter by driving it with a clean, full-scale **sine** and taking
an **FFT** of the captured samples. The spectrum exposes everything at once.

```mermaid
flowchart LR
  GEN["low-distortion sine source"] --> DUT["converter under test"]
  DUT --> CAP["capture N samples"]
  CAP --> WIN["window (or coherent sampling)"]
  WIN --> FFT["FFT"]
  FFT --> METR["SNR, SINAD, SFDR, THD, ENOB"]
```

From the spectrum:

- **SNR** — signal bin over the summed noise bins.
- **THD** — total power in the harmonics.
- **SINAD** — signal over (noise + distortion); feeds **ENOB**
  $= (\mathrm{SINAD} - 1.76)/6.02$.
- **SFDR** — signal to the tallest spur.

```plot
{"title": "FFT of an ADC output: fundamental, harmonics, noise floor", "xLabel": "frequency bin", "yLabel": "level (dB)", "xRange": [0, 10], "yRange": [-110, 5], "functions": [{"expr": "-100 + 0*x", "label": "noise floor", "color": "#94a3b8"}], "points": [{"x": 1, "y": 0, "label": "fundamental", "color": "#2563eb", "size": 7}, {"x": 2, "y": -68, "label": "2nd harmonic (SFDR spur)", "color": "#dc2626", "size": 6}, {"x": 3, "y": -80, "label": "3rd harmonic", "color": "#dc2626", "size": 5}]}
```

Two practical rules: use a **coherent** number of cycles (an integer number of
input periods in the record) or a good **window** to avoid spectral leakage
smearing the bins; and pick a prime-ish ratio so harmonics do not land on the
fundamental. **Static** tests (INL/DNL) use a histogram from a slow ramp or a
busy sine instead.

**Next:** test what you've learned.
