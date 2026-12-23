
# Homology modeling: structure follows sequence

When two proteins share a common ancestor (are **homologous**), their 3D
structures are far more conserved than their sequences. This is the foundation of
**homology (comparative) modeling**: if a **query** sequence is similar enough to
a protein of known structure (a **template**), we can copy the template's fold
and thread the query onto it.

The standard pipeline is: (1) find templates by sequence search, (2) align query
to template, (3) build the backbone from aligned regions, (4) model loops and
side chains, (5) refine and assess. Tools such as **MODELLER** and **SWISS-MODEL**
implement this.

```mermaid
flowchart LR
  QUERY["Query sequence"] --> SEARCH["Template search"]
  SEARCH --> ALIGN["Query-template alignment"]
  ALIGN --> BUILD["Backbone from template"]
  BUILD --> LOOPS["Loop & side-chain modeling"]
  LOOPS --> REFINE["Refine & assess"]
```

Model accuracy depends strongly on **sequence identity** to the template.
Above ~50% identity models are excellent; the **twilight zone** below ~25–30%
is unreliable. Backbone error (RMSD) rises sharply as identity falls:

```plot
{"title": "Model error vs template identity", "xLabel": "sequence identity (%)", "yLabel": "expected RMSD (Å)", "xRange": [10, 90], "yRange": [0, 10], "grid": true, "functions": [{"expr": "20*exp(-0.05*x)", "label": "RMSD", "color": "#2563eb"}]}
```

**Next:** what to do when no template is detectable.
