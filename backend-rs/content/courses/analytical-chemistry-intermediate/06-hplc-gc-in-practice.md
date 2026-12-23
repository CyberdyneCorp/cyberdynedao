
# HPLC & GC in practice

Two instrument families dominate. **HPLC** (high-performance liquid
chromatography) pumps a liquid mobile phase at high pressure through a packed
column; **reversed-phase** HPLC (a nonpolar C18 stationary phase, polar
water/acetonitrile mobile phase) is the default for most organic analytes.
**Gradient elution** ramps the mobile-phase strength over the run so early and
late peaks both come off sharply.

**GC** (gas chromatography) carries volatile, thermally stable analytes in an
inert gas (He, H₂) through a long capillary column inside a programmable oven;
temperature programming plays the role gradients play in HPLC.

```mermaid
flowchart LR
  I["Injector"] --> P["Pump / carrier gas"]
  P --> COL["Column (stationary phase)"]
  COL --> DET["Detector"]
  DET --> DATA["Chromatogram + integration"]
```

Detector choice sets sensitivity and selectivity: UV/diode-array and
fluorescence for HPLC; flame-ionisation (FID) and electron-capture (ECD) for GC;
and mass spectrometry coupled to either (LC-MS, GC-MS) for identification.
Quantitation integrates peak area, which is proportional to amount over the
linear range:

```plot
{"title": "Peak area vs injected amount", "xLabel": "injected amount (ng)", "yLabel": "peak area", "xRange": [0, 10], "yRange": [0, 12], "grid": true, "functions": [{"expr": "1.15*x", "label": "linear response", "color": "#2563eb"}]}
```

Method robustness comes from controlling temperature, flow, injection volume and
column condition — the unglamorous discipline behind reproducible data.

**Next:** measuring with electrons — electroanalysis.
