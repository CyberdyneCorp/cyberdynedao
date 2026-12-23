
# What is QSAR?

A **quantitative structure-activity relationship (QSAR)** is a mathematical model
that connects the *structure* of a molecule, encoded as numerical **descriptors**,
to a measured **property or biological activity**. The founding idea, due to
Corwin Hansch in the 1960s, is simple but powerful: if similar molecules have
similar activities, then activity must be a function of measurable structural
features, and we can *fit* that function and use it to predict untested compounds.

Formally we seek $A = f(D_1, D_2, \dots, D_n)$, where $A$ is activity and the
$D_i$ are descriptors (lipophilicity, electronic, steric, topological). A QSAR
model lets a medicinal chemist prioritize which analogues to synthesize, saving
time and reagents — virtual screening before bench work.

```plot
{"title": "Activity rises then falls with lipophilicity (Hansch)", "xLabel": "logP", "yLabel": "relative activity", "xRange": [-2, 8], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "exp(-0.18*(x-3)^2)", "label": "activity", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  STR["Molecular structure"] --> DESC["Numerical descriptors"]
  DESC --> MODEL["QSAR model f(D)"]
  MODEL --> PRED["Predicted activity"]
  PRED --> RANK["Rank/prioritize analogues"]
```

**Next:** how biological activity is actually measured and expressed.
