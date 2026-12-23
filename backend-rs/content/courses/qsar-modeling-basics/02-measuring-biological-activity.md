
# Measuring biological activity

QSAR needs a **dependent variable**: a clean, comparable measure of potency.
The most common come from dose-response assays. The half-maximal **IC50** is the
concentration that inhibits 50% of a target's activity; **EC50** is the analogous
concentration for an agonist response; **Ki** is an inhibition constant corrected
for substrate competition. Binding affinity is often reported as the dissociation
constant **Kd**.

A dose-response curve plotting effect against **log concentration** is sigmoidal,
described by the Hill equation $E = \frac{E_{max}[L]^n}{EC_{50}^n + [L]^n}$, where
$n$ is the Hill slope. The midpoint of the sigmoid is the EC50/IC50.

```plot
{"title": "Sigmoidal dose-response curve", "xLabel": "log concentration", "yLabel": "fractional response", "xRange": [0, 10], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "response", "color": "#16a34a"}]}
```

Crucially, QSAR almost never models IC50 directly. Potencies span orders of
magnitude, so we use the **negative log molar potency**, $pIC_{50} = -\log_{10}(IC_{50})$
(with IC50 in molar units). This spreads the data evenly, makes it additive in
free-energy terms, and turns a multiplicative scale into a linear one suitable
for regression.

```mermaid
flowchart LR
  ASSAY["Dose-response assay"] --> IC["IC50 / EC50 / Ki"]
  IC --> PLOG["pIC50 = -log10(IC50)"]
  PLOG --> Y["QSAR response variable"]
```

**Next:** turning a molecule into the numbers a model can read.
