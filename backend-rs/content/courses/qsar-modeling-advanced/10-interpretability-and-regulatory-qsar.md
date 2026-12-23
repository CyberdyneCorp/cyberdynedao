
# Interpretability and regulatory QSAR

Powerful models are only useful if chemists trust and act on them, and if
regulators accept them. **Interpretability** turns predictions into design
guidance: **SHAP** values and feature-importance scores attribute a prediction
to individual descriptors; **atom/fragment attribution** and attention maps in
GNNs highlight which substructures drive activity; **matched-molecular-pair**
analysis validates that the model's learned transformations match real SAR.

For regulatory use (e.g. REACH read-across, toxicity prediction), a QSAR must
satisfy the **five OECD principles**: a defined endpoint; an unambiguous
algorithm; a defined applicability domain; appropriate measures of goodness-of-fit,
robustness and predictivity; and, where possible, a mechanistic interpretation.
A model that scores well but cannot articulate these is not deployable.

Confidence should also be quantified. **Conformal prediction** and ensemble
variance produce calibrated prediction intervals: as required coverage rises, the
interval widens, making the accuracy-vs-confidence trade-off explicit:

```plot
{"title": "Prediction interval width vs required confidence", "xLabel": "required confidence level", "yLabel": "interval width (pIC50)", "xRange": [0, 1], "yRange": [0, 2.1], "grid": true, "functions": [{"expr": "0.3/(1.02-x)", "label": "interval width", "color": "#dc2626"}]}
```

```mermaid
flowchart TB
  MOD["Trained QSAR model"] --> INT["Interpret: SHAP, attribution, MMP"]
  MOD --> OECD["OECD: endpoint, algorithm, AD, stats, mechanism"]
  MOD --> CONF["Conformal / ensemble uncertainty"]
  INT --> DEP["Trusted, deployable, regulatory-grade model"]
  OECD --> DEP
  CONF --> DEP
```

**Next:** test what you have learned.
