# Running the virtual screen

A validated model becomes a **virtual screen**: rank a large library so the few
compounds you can afford to test are the most promising. **Ligand-based**
screening scores each library molecule with your QSAR model or by similarity to
known actives; **structure-based** uses docking (next lesson).

Because actives are rare (often <1%), success is measured by **enrichment**, not
raw accuracy. The **enrichment factor** at the top $x\%$ is

$$EF_{x\%} = \frac{\text{actives found in top } x\%}{\text{actives expected by random}}$$

and the overall ranking is summarized by **ROC-AUC** — or, better for early
recognition, **BEDROC**, which up-weights actives at the very top of the list.

```plot
{"title": "ROC: a useful ranker vs random", "xLabel": "false positive rate", "yLabel": "true positive rate", "xRange": [0, 1], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "sqrt(x)", "label": "ranker", "color": "#2563eb"}, {"expr": "x", "label": "random", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  Lib[Library e.g. Enamine REAL] --> Score[Score with QSAR / similarity]
  Score --> Rank[Rank]
  Rank --> Top[Take top fraction]
  Top --> Next[Dock + inspect]
```

**Next:** structure-based scoring of the shortlist with docking.
