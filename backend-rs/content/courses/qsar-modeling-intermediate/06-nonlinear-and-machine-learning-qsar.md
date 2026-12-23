
# Nonlinear and machine-learning QSAR

Many structure-activity relationships are genuinely **nonlinear**, and modern
QSAR reaches for machine learning. **Random forests** average many decision trees
grown on bootstrap samples and random descriptor subsets; they are robust,
handle interactions and collinearity gracefully, and rank descriptor importance.
**Gradient-boosted trees** (XGBoost, LightGBM) often top benchmark leaderboards.

**Support vector machines (SVMs)** with a radial-basis kernel fit smooth
nonlinear surfaces by mapping descriptors into a high-dimensional space.
**Artificial neural networks** — and, for molecular graphs, **graph neural
networks (GNNs)** that learn descriptors directly from the bonded structure —
capture complex patterns when data are plentiful.

The catch is the **bias-variance trade-off**: flexible models can chase noise.
Performance typically improves with more training data (the learning curve) but
plateaus, and flexibility must be matched to dataset size:

```plot
{"title": "Learning curve: accuracy vs training-set size", "xLabel": "training-set size (x100)", "yLabel": "predictive accuracy", "xRange": [0, 10], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "1 - exp(-0.5*x)", "label": "accuracy", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  ML["Nonlinear QSAR"] --> RF["Random forest / boosting"]
  ML --> SVM["SVM (RBF kernel)"]
  ML --> NN["Neural nets / GNN"]
  RF --> TRADE["Match flexibility to data size"]
  SVM --> TRADE
  NN --> TRADE
```

**Next:** the validation that separates real models from lucky fits.
