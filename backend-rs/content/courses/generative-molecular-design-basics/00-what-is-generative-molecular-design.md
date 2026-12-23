
# What is generative molecular design

**Generative molecular design** uses machine-learning models that *propose new
molecules* rather than only screen existing ones. Classical **virtual
screening** ranks a fixed library; a generative model instead learns a
distribution $p(x)$ over valid molecules and **samples** novel candidates,
optionally biased toward desired properties.

The motivation is the size of chemical space. The number of small,
drug-like organic molecules is estimated near $10^{60}$ — far beyond any
library we could enumerate or test. We need models that explore this space
intelligently.

```mermaid
flowchart LR
  DATA["Known molecules (ChEMBL, ZINC)"] --> MODEL["Generative model learns p(x)"]
  MODEL --> SAMPLE["Sample novel candidates"]
  SAMPLE --> SCORE["Score: validity, drug-likeness, activity"]
  SCORE -->|feedback| MODEL
  SCORE --> SYN["Synthesize & test best hits"]
```

A useful mental picture: the achievable goodness of a campaign rises steeply as
the model learns chemistry, then saturates once it captures the data
distribution — further gains require better objectives or data.

```plot
{"title": "Design quality vs model training", "xLabel": "training effort", "yLabel": "fraction useful candidates", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "useful fraction", "color": "#2563eb"}]}
```

The promise: faster hit discovery, novel scaffolds outside patented space, and
designs steered toward potency, solubility and synthesizability at once.

**Next:** how we turn a molecule into something a model can read.
