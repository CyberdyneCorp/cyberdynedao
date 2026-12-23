
# Interpretability: SHAP, attention and saliency

In biology a prediction is rarely enough — we must know *why*, both for trust and
to generate hypotheses. **Interpretability** methods explain model behaviour.

**Global** methods describe the whole model (permutation importance, partial
dependence). **Local** methods explain one prediction: **LIME** fits a simple
surrogate around an example, and **SHAP** assigns each feature a contribution
based on cooperative game theory (Shapley values), with the appealing property
that contributions sum to the prediction. For deep models, **saliency maps** and
**Grad-CAM** highlight influential pixels or bases, and **attention** weights
suggest which positions a transformer focused on.

```mermaid
flowchart TB
  MODEL["Trained model"] --> GLOBAL["Global: permutation importance, PDP"]
  MODEL --> LOCAL["Local: SHAP, LIME"]
  MODEL --> DEEP["Deep: saliency, Grad-CAM, attention"]
  GLOBAL --> HYP["Hypotheses & trust"]
  LOCAL --> HYP
  DEEP --> HYP
```

A caution: feature importance signals **association, not causation**, and
attention is not a faithful explanation. As a model grows more complex,
faithfully explaining it gets harder — the interpretability-accuracy tension:

```plot
{"title": "Explanation fidelity vs model complexity", "xLabel": "model complexity", "yLabel": "explanation fidelity", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.25*x)", "label": "harder to explain as it grows", "color": "#dc2626"}]}
```

**Next:** calibration and uncertainty for decisions.
