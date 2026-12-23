
# Cancer: hallmarks and growth kinetics

Cancer is a disease of **dysregulated cell behaviour** arising from somatic
mutation and selection. Hanahan and Weinberg's **hallmarks** include sustained
proliferative signalling, evading growth suppressors, resisting apoptosis,
enabling replicative immortality, inducing angiogenesis, and activating
invasion/metastasis — plus enabling characteristics like genome instability and
immune evasion.

```mermaid
flowchart LR
  ONC["Oncogene activation (Ras, Myc)"] --> PROL["Excess proliferation"]
  TSG["Tumor-suppressor loss (p53, Rb)"] --> PROL
  PROL --> CLONE["Clonal expansion + selection"]
  CLONE --> INV["Invasion / metastasis"]
```

Tumour growth is **not** purely exponential: nutrient and oxygen limits make it
**Gompertzian** — fast early, decelerating as the tumour enlarges. Compare an
early exponential phase with a saturating realistic curve:

```plot
{"title": "Tumor growth: exponential vs saturating", "xLabel": "time (relative)", "yLabel": "tumor burden (relative)", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "exp(0.3*x)", "label": "early exponential", "color": "#dc2626"}, {"expr": "9*x/(2+x)", "label": "saturating (resource-limited)", "color": "#2563eb"}]}
```

**Driver** mutations confer fitness; **passenger** mutations ride along.
Therapy targets dependencies — kinase inhibitors (imatinib vs BCR-ABL),
synthetic lethality (PARP inhibitors in BRCA-mutant tumours), and immune
checkpoint blockade (anti-PD-1/PD-L1).

**Next:** seeing cells beyond the diffraction limit.
