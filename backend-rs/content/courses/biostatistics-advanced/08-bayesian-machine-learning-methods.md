
# Bayesian & machine-learning methods

Modern biostatistics blends **Bayesian** reasoning and **machine learning** for
high-dimensional, complex data.

**Bayesian inference** updates a prior into a **posterior** via Bayes' rule,
$p(\theta\mid \text{data}) \propto p(\text{data}\mid\theta)\,p(\theta)$, computed
with **MCMC** (Stan, PyMC) or variational methods. It yields full **credible
intervals** and **shrinks** noisy gene-level estimates toward a shared
distribution — exactly what `limma` and DESeq2 do empirically to stabilise small
samples.

**Machine learning** tackles $p \gg n$ problems (thousands of genes, few samples):
- **Penalised regression** — LASSO ($\ell_1$) drives coefficients to zero for
  biomarker selection; ridge ($\ell_2$) and elastic net handle collinearity.
- **Random forests / gradient boosting** for non-linear prediction.
- **Cross-validation** to estimate out-of-sample error and avoid overfitting.

```mermaid
flowchart LR
  A[High-dim omics data] --> B[Feature selection - LASSO]
  A --> C[Bayesian shrinkage]
  B --> D[Model]
  C --> D
  D --> E[Cross-validate]
  E --> F[Validate on held-out cohort]
```

Penalty strength trades fit against simplicity; the effective number of selected
features falls as the penalty $\lambda$ rises:

```plot
{"title": "LASSO: effective coefficients vs penalty λ", "xLabel": "penalty λ", "yLabel": "nonzero coefficients", "xRange": [0, 10], "yRange": [0, 20], "grid": true, "functions": [{"expr": "20*exp(-0.5*x)", "label": "selected features", "color": "#dc2626"}]}
```

The constant theme: borrow strength across features, regularise hard, and
**validate on an independent cohort** before any biological claim.

**Next:** test your advanced mastery.
