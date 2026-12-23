
# Validation, QA/QC & reproducibility

State-of-the-art instruments are worthless without **method validation** —
documented evidence that a method is fit for purpose. Core figures of merit:
**accuracy** (closeness to a reference/spike recovery), **precision** (repeat-
ability and intermediate precision), **linearity** and range, **LOD/LOQ**,
**selectivity/specificity**, and **robustness** to small deliberate changes.

```mermaid
flowchart LR
  DEV["Method development"] --> VAL["Validation (accuracy, precision, LOD)"]
  VAL --> QC["Routine QA/QC"]
  QC --> CHK["Blanks, spikes, control charts"]
  CHK --> REL["Released result"]
  CHK -->|"out of control"| INV["Investigate / recalibrate"]
```

In routine operation, **QA/QC** keeps a validated method honest: method blanks
catch contamination, spiked recoveries track accuracy, and **control charts**
flag drift when a check standard wanders beyond warning ($\pm2\sigma$) or action
($\pm3\sigma$) limits. The expected fraction of in-control points outside
$\pm k\sigma$ falls steeply with $k$:

```plot
{"title": "Control-chart: out-of-limit probability vs k sigma", "xLabel": "limit width k (sigma)", "yLabel": "fraction beyond +/- k", "xRange": [0, 4], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-x*x/2)", "label": "tail probability proxy", "color": "#dc2626"}]}
```

For omics and ML results, reproducibility also demands **reported uncertainty**,
shared raw data and code, batch-effect correction, and independent-cohort
validation. The discipline of QA/QC is what separates a publishable signal from
an irreproducible artefact.

**Next:** check your mastery of the advanced material.
