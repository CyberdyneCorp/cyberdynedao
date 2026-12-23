
# The applicability domain

A QSAR model is only reliable for compounds *similar to those it was trained on*.
The **applicability domain (AD)** is the region of descriptor space where
predictions can be trusted; extrapolating outside it gives unreliable numbers no
matter how good the global statistics look. Defining and reporting the AD is one
of the OECD principles for regulatory acceptance.

Several methods bound the domain. The **range/box** method bounds each descriptor;
the **leverage** approach uses the diagonal of the hat matrix $H = X(X^{T}X)^{-1}X^{T}$
and flags compounds above a warning leverage $h^{*} = 3p/n$ in a Williams plot of
standardized residuals vs leverage. **Distance-to-model** (e.g. k-nearest-neighbour
distance in descriptor space) and **probability-density** methods are also common.

Prediction reliability decays as a compound drifts from the training centroid:

```plot
{"title": "Prediction reliability vs distance from training data", "xLabel": "distance to model (descriptor space)", "yLabel": "reliability", "xRange": [0, 10], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "reliability", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  NEW["New compound"] --> CHK["Inside applicability domain?"]
  CHK -->|"yes"| PRED["Reliable prediction"]
  CHK -->|"no"| FLAG["Flag: extrapolation, low confidence"]
```

**Next:** deep learning that designs and predicts on molecular graphs.
