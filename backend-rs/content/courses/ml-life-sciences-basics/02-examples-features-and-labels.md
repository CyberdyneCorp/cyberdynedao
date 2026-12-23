
# Examples, features and labels

ML organises data as a **design matrix** $X$ of shape $n \times p$: $n$
**examples** (rows, e.g. patients or cells) each described by $p$ **features**
(columns, e.g. expression of $p$ genes). In **supervised** learning each example
also has a **label** $y$ — a class (malignant/benign) or a number (drug $IC_{50}$).

Choosing and preparing features is **feature engineering**. Biological features
are often on wildly different scales, so we **standardise** each to zero mean and
unit variance, $z = \frac{x - \mu}{\sigma}$, so that no single gene dominates by
magnitude alone.

```mermaid
flowchart LR
  RAW["Raw measurements"] --> CLEAN["Clean / normalize"]
  CLEAN --> ENC["Encode categorical, scale numeric"]
  ENC --> X["Design matrix X (n x p)"]
  X --> Y["Labels y"]
```

A defining feature of biology is that $p$ often greatly exceeds $n$ — thousands
of genes, dozens of samples (the "large $p$, small $n$" regime). This makes
models prone to fitting noise, so the number of features we can safely use grows
only slowly with sample size.

```plot
{"title": "Safe model capacity vs sample size", "xLabel": "number of samples n", "yLabel": "usable features (relative)", "xRange": [0, 100], "yRange": [0, 12], "grid": true, "functions": [{"expr": "sqrt(x)", "label": "capacity grows sub-linearly", "color": "#16a34a"}]}
```

**Next:** the three broad styles of learning.
