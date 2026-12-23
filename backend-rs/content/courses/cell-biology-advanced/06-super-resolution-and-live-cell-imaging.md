
# Super-resolution and live-cell imaging

Conventional light microscopy is capped by **diffraction** at
$d \approx \lambda / (2\,\text{NA}) \approx 200$ nm. **Super-resolution**
techniques break this limit:

| Method | Principle | Resolution |
|--------|-----------|-----------|
| STED | depletes fluorescence at the periphery of the spot | ~30-80 nm |
| PALM/STORM | localises single blinking molecules | ~10-30 nm |
| SIM | structured illumination, frequency mixing | ~100 nm |
| Expansion microscopy | physically swells the sample | effective ~70 nm |

```mermaid
flowchart LR
  SAMP["Fluorescent sample"] --> EXC["Excitation"]
  EXC --> MOD["Spatial/temporal modulation (STED / blinking / SIM)"]
  MOD --> LOC["Localization / reconstruction"]
  LOC --> IMG["Super-resolved image"]
```

In single-molecule localisation, precision improves with the number of detected
**photons** $N$ roughly as $\sigma \approx s/\sqrt{N}$ — more photons, sharper
localisation, with diminishing returns:

```plot
{"title": "Localization precision vs photon count", "xLabel": "photons detected N (relative)", "yLabel": "localization error sigma", "xRange": [1, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/sqrt(x)", "label": "sigma ~ 1/sqrt(N)", "color": "#2563eb"}]}
```

**Live-cell** imaging adds dynamics: genetically encoded reporters (GFP fusions,
GCaMP for Ca²⁺, FRET biosensors), light-sheet microscopy for low-phototoxicity
volumetric movies, and FRAP/photoactivation to measure mobility.

**Next:** reading single cells at genomic scale.
