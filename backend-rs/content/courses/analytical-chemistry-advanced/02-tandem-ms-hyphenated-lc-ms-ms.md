
# Tandem MS & hyphenated LC-MS/MS

Coupling a separation to MS — **LC-MS** or **GC-MS** — adds a retention-time
axis, so co-eluting or isobaric species are resolved before detection.
**Tandem MS (MS/MS)** goes further: a first analyzer selects a **precursor**
ion, a collision cell fragments it, and a second analyzer scans the
**product** ions, giving structural specificity.

For targeted quantitation, triple-quadrupole instruments run **selected/multiple
reaction monitoring (SRM/MRM)**: only a specific precursor-to-product
transition is recorded, suppressing background and yielding the field's lowest
detection limits.

```mermaid
flowchart LR
  LC["LC separation"] --> ESI["ESI source"]
  ESI --> Q1["Q1: select precursor"]
  Q1 --> Q2["q2: collision cell (CID)"]
  Q2 --> Q3["Q3: select product"]
  Q3 --> DET["Detector (MRM transition)"]
```

Quantitation uses a **stable-isotope-labelled internal standard** (the same
molecule with ¹³C/¹⁵N) that co-elutes and ionises identically, correcting for
ion-suppression matrix effects. The analyte/IS area ratio is linear in
concentration over orders of magnitude:

```plot
{"title": "Isotope-dilution calibration (analyte/IS ratio)", "xLabel": "concentration (ng/mL)", "yLabel": "analyte/IS area ratio", "xRange": [0, 10], "yRange": [0, 12], "grid": true, "functions": [{"expr": "1.2*x", "label": "linear response", "color": "#2563eb"}]}
```

Accurate-mass full-scan acquisition (DDA/DIA) instead supports **untargeted**
discovery, where thousands of features are catalogued for later annotation.

**Next:** the other great structural probe — NMR.
