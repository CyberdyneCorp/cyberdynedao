# Reading the metrics that gate each stage

Each stage of the project has its own honest metric, and confusing them is a
classic mistake. For the **QSAR model**, report $R^2$ and RMSE on a scaffold
split. For the **virtual screen**, report enrichment factor, ROC-AUC and
BEDROC — never plain accuracy, which is meaningless when actives are 1%. For
**generation**, report validity, uniqueness, novelty and SA score alongside
predicted potency.

For classification thresholds (active vs inactive), precision and recall trade
off; the **F1 score** balances them:

$$F_1 = \frac{2\,P\,R}{P + R}$$

```mermaid
flowchart TB
  Stage[Pipeline stage] --> Q{Which metric?}
  Q -->|QSAR regression| R2[R^2 / RMSE on scaffold split]
  Q -->|virtual screen| EF[EF / ROC-AUC / BEDROC]
  Q -->|generation| GV[validity / novelty / SA]
  Q -->|classifier| F1[precision / recall / F1]
```

A model that wins on the wrong metric can still fail the project. Always tie
each number back to the success criteria you wrote in the plan.

```plot
{"title": "Precision-recall trade-off", "xLabel": "recall", "yLabel": "precision", "xRange": [0, 1], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1-x^2", "label": "PR curve", "color": "#2563eb"}]}
```

**Next:** check your knowledge.
