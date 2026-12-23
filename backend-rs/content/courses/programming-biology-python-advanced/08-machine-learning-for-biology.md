
# Machine learning for biology

When rules are unknown, learn them from data. **scikit-learn** offers a uniform
`fit`/`predict` API for classification (disease vs healthy), regression
(predicting drug response) and clustering (cell types from scRNA-seq).

```python
from sklearn.ensemble import RandomForestClassifier
from sklearn.model_selection import cross_val_score

X = logcpm.T.values        # samples × genes
y = labels                 # phenotype per sample
clf = RandomForestClassifier(n_estimators=300)
scores = cross_val_score(clf, X, y, cv=5)
```

```mermaid
flowchart LR
  A[features: genes × samples] --> B[train / test split]
  B --> C[fit model]
  C --> D[cross-validate]
  D --> E[evaluate: ROC, AUC]
  E --> F[interpret: feature importance]
```

Biology brings hard constraints: **many features, few samples** ($p \gg n$)
invites overfitting, so use **cross-validation**, **regularisation** and an
**independent test cohort**. Evaluate classifiers with the **ROC curve** and its
area (AUC); a perfect model bows toward the top-left, random sits on the
diagonal:

```plot
{"title": "ROC curve: good model vs random", "xLabel": "false positive rate", "yLabel": "true positive rate", "xRange": [0, 1], "yRange": [0, 1], "grid": true, "functions": [{"expr": "sqrt(x)", "label": "good classifier", "color": "#16a34a"}, {"expr": "x", "label": "random", "color": "#dc2626"}]}
```

State of the art now includes **deep learning** — AlphaFold for structure
prediction, CNNs for variant effect, transformers for protein language models —
all reachable from Python (PyTorch, TensorFlow). The constant rule: hold out
data, report honest error, and validate biologically before claiming discovery.

**Next:** test your advanced mastery.
