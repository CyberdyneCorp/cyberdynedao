
# Chemometrics & machine learning for analytical data

**Chemometrics** applies statistics and machine learning to chemical
measurements. The first move on a wide spectral or omics matrix is **dimension
reduction**: **principal component analysis (PCA)** finds orthogonal directions
of maximum variance, projecting samples into a few interpretable components for
unsupervised exploration and outlier detection.

For prediction, the field's workhorse is **partial least squares (PLS)**, which
unlike PCA finds components that maximise covariance with the response — ideal
for NIR/Raman quantitation and PLS-DA classification of disease vs control. The
explained variance accumulates and saturates with added components, guiding how
many to keep:

```plot
{"title": "Cumulative variance explained vs components", "xLabel": "number of components", "yLabel": "cumulative variance (fraction)", "xRange": [1, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "saturating fit", "color": "#16a34a"}]}
```

Modern pipelines add regularised regression (LASSO for biomarker selection),
random forests and gradient boosting, and — for raw spectra and chromatograms —
**convolutional neural networks** and transformers that learn features directly.
Deep models also now **predict spectra** (e.g. peptide fragmentation, retention
time, NMR shifts) to improve identification.

```mermaid
flowchart LR
  RAW["Raw spectra / feature matrix"] --> PRE["Preprocess + scale"]
  PRE --> DR["PCA / PLS dimension reduction"]
  DR --> MOD["ML model (PLS-DA / RF / CNN)"]
  MOD --> CV["Cross-validation + permutation test"]
  CV --> RES["Biomarkers / prediction"]
```

The cardinal rule with "large $p$, small $n$" data is **honest validation**:
nested cross-validation, an untouched test set, and permutation tests, because
flexible models overfit noise and produce confident nonsense otherwise.

**Next:** the final assessment.
