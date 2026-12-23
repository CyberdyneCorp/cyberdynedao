# Supervised classification (maximum likelihood, random forest)

In **supervised** classification you first draw **training samples** -
pixels you know the class of (this polygon is water, that one is forest).
The algorithm learns each class's spectral pattern from those samples,
then labels every pixel in the scene. It answers "map these specific
classes I care about."

Two widely used classifiers:

**Maximum Likelihood (MLC)** is the classic statistical method. It models
each class as a multivariate normal distribution in band space (a mean
vector and covariance from the training pixels) and assigns each pixel to
the class under which it is **most probable**:

```text
For pixel x, pick the class k that maximizes the probability
density p(x | class_k), estimated from each class's training
mean and covariance. Assign x to argmax_k p(x | class_k).
```

**Random Forest (RF)** is the modern default: an **ensemble** of many
decision trees, each trained on a random subset of the pixels and bands;
the class is the **majority vote** of the trees. It handles nonlinear
boundaries, mixes band and index inputs freely, and rarely overfits:

```python
from sklearn.ensemble import RandomForestClassifier
# X_train: (n_samples, n_features) band + index values
# y_train: known class label per sample
rf = RandomForestClassifier(n_estimators=300, random_state=42)
rf.fit(X_train, y_train)
class_map = rf.predict(X_all).reshape(h, w)
```

You must judge how good the map is. Hold back some labeled pixels as a
**test set** and build a **confusion matrix** comparing predicted vs true
classes; the headline number is **overall accuracy**, and per-class you
report producer's and user's accuracy (or the **kappa** coefficient):

```text
overall accuracy = correctly classified test pixels / total test pixels
```

```mermaid
graph TD
    TRAIN["Labeled training samples"] --> FIT["Fit classifier MLC or RF"]
    FIT --> PREDICT["Predict class for every pixel"]
    PREDICT --> MAP["Land cover map"]
    TEST["Held out test pixels"] --> CM["Confusion matrix"]
    MAP --> CM
    CM --> ACC["Overall accuracy and kappa"]
```

Remember: supervised means you supply the classes as training data;
random forest is the robust default, and you always validate on held-out
pixels with a confusion matrix.
