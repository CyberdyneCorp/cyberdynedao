
# Types of learning: supervised, unsupervised, reinforcement

ML problems fall into three broad families distinguished by what feedback the
model gets.

- **Supervised learning** uses labelled examples to predict $y$ from $X$.
  *Classification* predicts a category (disease subtype); *regression* predicts a
  number (gene expression level, binding affinity).
- **Unsupervised learning** has no labels and finds structure: *clustering*
  groups similar cells (e.g. Leiden clustering of single-cell data) and
  *dimensionality reduction* (PCA, UMAP) compresses many genes into a few axes.
- **Reinforcement learning** learns a policy by trial and error against a reward,
  used for example in de novo molecule design and adaptive experiment selection.

```mermaid
flowchart TB
  ML["Machine learning"] --> SUP["Supervised: X -> y"]
  ML --> UNS["Unsupervised: structure in X"]
  ML --> RL["Reinforcement: actions -> reward"]
  SUP --> CLS["Classification"]
  SUP --> REG["Regression"]
  UNS --> CLU["Clustering"]
  UNS --> DR["Dimensionality reduction"]
```

In unsupervised analysis, adding clusters always fits training data better, but
the *gain* in explained variation diminishes — the basis for "elbow" heuristics
that pick a sensible number of groups.

```plot
{"title": "Explained variation vs number of clusters", "xLabel": "number of clusters k", "yLabel": "explained variation", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "diminishing returns (elbow)", "color": "#dc2626"}]}
```

**Next:** why fitting the training data perfectly is a trap.
