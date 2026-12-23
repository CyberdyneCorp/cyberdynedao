
# Mass spectrometry: ionisation & the mass spectrum

A mass spectrometer weighs molecules. It **ionises** the analyte, **separates**
ions by mass-to-charge ratio $m/z$, and **detects** their abundance, producing a
spectrum of intensity versus $m/z$. Three stages, always:

```mermaid
flowchart LR
  S["Sample"] --> ION["Ion source (ESI / MALDI / EI)"]
  ION --> ANA["Mass analyzer (TOF / quadrupole / Orbitrap)"]
  ANA --> DET["Detector"]
  DET --> SPEC["Mass spectrum (m/z vs intensity)"]
```

**Soft** ionisation — **electrospray (ESI)** and **MALDI** — transfers intact
biomolecules into the gas phase, key for proteins and metabolites. **Hard**
electron ionisation (EI) fragments molecules reproducibly, giving library-
searchable GC-MS spectra. ESI often produces multiply charged ions, so a
$10\,\text{kDa}$ protein appears at modest $m/z$.

**Resolving power** $R=m/\Delta m$ determines whether two near-isobaric ions are
distinguished; high-resolution analyzers (Orbitrap, TOF) reach $R>10^5$, giving
accurate masses good to a few ppm — enough to assign molecular formulae. A
simulated isotope cluster shows the resolved peaks:

```plot
{"title": "Resolved isotope peaks in a mass spectrum", "xLabel": "m/z (offset)", "yLabel": "relative intensity", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-(x-3)^2/0.05)", "label": "monoisotopic", "color": "#2563eb"}, {"expr": "0.6*exp(-(x-4)^2/0.05)", "label": "M+1", "color": "#dc2626"}]}
```

**Next:** coupling MS to chromatography for quantitation.
