
# QSAR and molecular descriptors

**Quantitative structure-activity relationship (QSAR)** models learn a function
mapping molecular **descriptors** to activity, $\text{Activity} = f(d_1, d_2,
\ldots, d_n)$. The classic Hansch linear form relates potency to physicochemical
terms, e.g.
$$\log\!\left(\frac{1}{C}\right) = a\,\log P + b\,\sigma + c\,E_s + d,$$
with $\log P$ (lipophilicity), Hammett $\sigma$ (electronic) and Taft $E_s$
(steric) parameters.

Descriptors range from simple **2D** (counts, topological indices, fingerprints)
to **3D** fields (CoMFA, CoMSIA). Modern QSAR uses machine learning — random
forests, gradient boosting, neural networks — over thousands of descriptors.
**Validation** is essential: split into training/test sets, report
cross-validated $q^2$ and external $R^2$, and define the **applicability
domain** beyond which predictions are unreliable. Beware **overfitting**: too
many descriptors on too few compounds memorise noise.

```mermaid
flowchart LR
  MOL["Molecules + activities"] --> DESC["Compute descriptors"]
  DESC --> SPLIT["Train / test split"]
  SPLIT --> MODEL["Fit QSAR model"]
  MODEL --> VAL["Cross-validate (q2, R2)"]
  VAL --> PRED["Predict new molecules"]
```

Activity often rises with lipophilicity then falls (toxicity, poor solubility)
— a parabolic Hansch relationship with an optimum $\log P$:

```plot
{"title": "Activity vs lipophilicity (Hansch parabola)", "xLabel": "logP", "yLabel": "log(1/C) activity", "xRange": [0, 8], "yRange": [0, 6], "grid": true, "functions": [{"expr": "6-0.4*(x-4)^2", "label": "optimum logP", "color": "#dc2626"}]}
```

**Next:** giving the receptor flexibility with molecular dynamics.
