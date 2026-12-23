
# Separation first: LC-MS and the chromatogram

A tryptic digest of a single sample can contain $10^5$ peptides. Spraying them
all at once overwhelms the mass spectrometer (**ion suppression** and spectral
overlap). The fix is to separate them in time first with **liquid chromatography
(LC)**, so the MS sees a manageable subset at each moment.

```mermaid
flowchart LR
  A["Peptide mixture"] --> B["C18 reversed-phase column"]
  B --> C["Gradient elution (increasing organic)"]
  C --> D["ESI source"]
  D --> E["MS records spectra over time"]
```

The dominant mode is **reversed-phase** LC on a C18 column: peptides bind to the
hydrophobic stationary phase and elute as the mobile phase becomes more organic
(acetonitrile) along a **gradient**. Each peptide leaves the column in a narrow
window, producing a peak in the **chromatogram** (intensity vs retention time).
The data are therefore three-dimensional: retention time, $m/z$, and intensity.

Chromatographic peaks are roughly Gaussian; resolution between two peaks depends
on the difference in retention time relative to peak width:

```plot
{"title": "Two co-eluting chromatographic peaks", "xLabel": "retention time (min)", "yLabel": "intensity", "xRange": [0,10], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "exp(-(x-4)*(x-4)/0.3)", "label": "peptide A", "color": "#2563eb"}, {"expr": "exp(-(x-5)*(x-5)/0.3)", "label": "peptide B", "color": "#dc2626"}]}
```

Better separation means fewer peptides competing for ionization at any instant —
directly improving depth of coverage.

**Next:** check your understanding of the basics.
