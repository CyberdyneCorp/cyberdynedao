
# Multi-parameter lead optimisation

Real drugs must satisfy many objectives at once — potency, selectivity,
solubility, permeability, metabolic stability, low hERG/toxicity — that often
**conflict**. **Multi-parameter optimisation (MPO)** formalises this trade-off.
A desirability function maps each property onto $[0,1]$ and combines them, e.g.
the geometric mean
$$D = \left(\prod_{i=1}^{n} d_i\right)^{1/n},$$
so a single failing property tanks the overall score. The CNS-MPO score is a
well-known example.

In practice, free-energy methods (FEP+) prioritise which analogues to make,
ADMET models filter liabilities, and the **design-make-test-analyse (DMTA)**
cycle iterates. AI is increasingly closing the loop: active-learning models
choose the next batch, and automated synthesis platforms execute it, compressing
cycle time dramatically.

```mermaid
flowchart LR
  D["Design candidates"] --> M["Make (synthesis)"]
  M --> T["Test (assays / ADMET)"]
  T --> A["Analyse + model"]
  A --> D
  A --> MPO["MPO desirability score"]
```

Because objectives are multiplied, the joint desirability falls steeply as the
number of independent must-pass criteria grows — optimisation gets harder fast:

```plot
{"title": "Joint desirability vs number of objectives", "xLabel": "number of objectives", "yLabel": "probability all pass", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.3*x)", "label": "harder with more goals", "color": "#dc2626"}]}
```

**Next:** how these methods played out in real drug-discovery campaigns.
