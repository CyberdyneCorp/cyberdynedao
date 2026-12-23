# Virtual screening and enrichment

**Virtual screening (VS)** ranks a large library so the few compounds you can
afford to test are the most promising. **Ligand-based VS** uses similarity or a
QSAR model; **structure-based VS** uses the protein structure (docking).

Success is measured by **enrichment**, not raw accuracy, because actives are rare
(often <1%). The **enrichment factor** at the top $x\%$ is

$$EF_{x\%} = \frac{\text{(actives found in top } x\%)}{\text{(actives expected by random)}}$$

and the ranking is summarized by **ROC-AUC** or, better for early recognition,
**BEDROC** which up-weights actives ranked near the top.

```plot
{"title": "ROC curve: good ranker vs random", "xLabel": "false positive rate", "yLabel": "true positive rate", "xRange": [0, 1], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "sqrt(x)", "label": "good ranker", "color": "#2563eb"}, {"expr": "x", "label": "random", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  L[Million-compound library] --> M[Score with model/docking]
  M --> R[Rank]
  R --> T[Pick top 1%]
  T --> A[Assay -> hits]
```

**Next:** the structure-based engine behind screening — docking.
