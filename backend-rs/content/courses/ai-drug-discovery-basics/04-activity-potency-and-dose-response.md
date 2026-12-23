# Activity, potency and dose-response

A compound's **potency** is how much is needed to produce an effect. The
canonical readout is a **dose-response curve**: response plotted against the
logarithm of concentration, which produces a sigmoid.

The **half-maximal** point defines potency. **IC50** is the concentration that
inhibits a process by 50%; **EC50** the concentration giving half-maximal
effect. Because activity spans orders of magnitude, we work in log units:
$pIC_{50} = -\log_{10}(IC_{50})$, so larger $pIC_{50}$ means more potent.

```plot
{"title": "Sigmoidal dose-response", "xLabel": "log[compound]", "yLabel": "response (fraction)", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "response", "color": "#2563eb"}]}
```

The curve's midpoint (here at $x=5$) is the EC50 on the log axis. Models in drug
discovery most often **regress** $pIC_{50}$ (a continuous potency) or
**classify** active vs inactive against a threshold.

```mermaid
flowchart LR
  C[Concentration sweep] --> R[Measure response]
  R --> Fit[Fit sigmoid]
  Fit --> P[IC50 / EC50 -> pIC50]
```

**Next:** predicting whether a molecule behaves like a drug.
