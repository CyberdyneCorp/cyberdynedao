
# First models: linear, logistic and k-NN

Three simple models cover a lot of ground.

**Linear regression** predicts a number as a weighted sum of features,
$\hat{y} = w_0 + \sum_j w_j x_j$, fitting weights by least squares. It is the
baseline for any regression task (e.g. predicting a continuous biomarker).

**Logistic regression** predicts a probability for classification by squashing
the linear score through a **sigmoid**, $p = \frac{1}{1 + e^{-z}}$, where
$z = w_0 + \sum_j w_j x_j$. Despite its name it is a classifier and is the
workhorse for disease-risk modelling.

**k-nearest neighbours (k-NN)** makes no equation: it labels a new example by the
majority vote of its $k$ closest training examples, relying purely on a distance.

```mermaid
flowchart TB
  X["Features x"] --> LIN["Linear: weighted sum"]
  X --> LOG["Logistic: sigmoid of weighted sum"]
  X --> KNN["k-NN: vote of nearest neighbours"]
  LIN --> NUM["Number"]
  LOG --> PROB["Probability / class"]
  KNN --> CLS["Class"]
```

The sigmoid maps any real score to a probability in $(0,1)$, giving logistic
regression its smooth, interpretable decision curve:

```plot
{"title": "Logistic sigmoid: score to probability", "xLabel": "linear score z", "yLabel": "predicted probability", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "p = 1/(1+e^-z)", "color": "#2563eb"}]}
```

**Next:** check your grasp of the fundamentals.
