# Machine learning for prediction

With clean data flowing, **machine learning (ML)** lets us predict
outcomes from patterns in history instead of from a fixed formula alone.
Three prediction problems dominate civil practice:

- **Cost and duration** - estimate a project's final cost or schedule from
  features of similar past projects (type, span, location, soil, complexity).
- **Demand** - forecast traffic on a road, ridership on a line, or water
  demand for a network, to size and operate infrastructure.
- **Deterioration** - predict how a pavement, deck, or pipe condition will
  decline over time, to plan intervention.

Most of these are **supervised learning**: you have historical examples
with known answers (**labels**), the model learns the mapping from
**features** to label, and you then predict on new cases. The iron rule
is to **evaluate on data the model never saw** (a held-out test set), or
you will fool yourself.

```mermaid
graph LR
    HIST["Historical labelled projects"] --> FEAT["Feature engineering"]
    FEAT --> SPLIT["Train and test split"]
    SPLIT --> TRAIN["Train model"]
    TRAIN --> EVAL["Evaluate on unseen test set"]
    EVAL --> PRED["Predict new project"]
    EVAL -->|"poor score"| FEAT
```

A compact, realistic cost-prediction example with scikit-learn:

```python
from sklearn.ensemble import GradientBoostingRegressor
from sklearn.model_selection import train_test_split
from sklearn.metrics import mean_absolute_error

# X: features per past project (area_m2, floors, soil_class, region_index...)
# y: final cost in currency units
X_train, X_test, y_train, y_test = train_test_split(
    X, y, test_size=0.2, random_state=42
)

model = GradientBoostingRegressor()
model.fit(X_train, y_train)

pred = model.predict(X_test)
mae = mean_absolute_error(y_test, pred)   # average error in currency units
print("Mean absolute error:", mae)
```

Two cautions that matter more in engineering than in most fields:

- **Correlation is not a load path.** An ML model finds patterns; it does
  not understand physics. Use it to *estimate and prioritize*, then check
  against engineering judgement and code requirements.
- **Distribution shift.** A model trained on past projects can be wrong on
  a genuinely novel design, material, or climate. Track its error over
  time and retrain; do not trust it blindly outside its training range.

Remember: ML predicts from patterns in history - powerful for cost,
demand and deterioration - but it estimates, it does not certify. The
engineer still owns the decision.
