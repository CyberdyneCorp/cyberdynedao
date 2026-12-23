
# Aggregating evidence into a target score

No single line of evidence is decisive, so platforms like **Open Targets**
combine many **data types** — genetic association, somatic mutations, known drugs,
differential expression, pathways, animal models, literature text-mining — into a
**target–disease association score**.

The recipe: within each data type, evidence is harmonised to a 0–1 score; data
types are aggregated by a **harmonic-sum** that rewards multiple independent
strands; and a weighted combination across data types yields an overall score in
$[0, 1]$. The harmonic sum, $\sum_i s_i / i$ over ranked scores $s_i$, is dominated
by the strongest evidence while still rewarding corroboration.

```mermaid
flowchart TB
  GEN["Genetic association"] --> AGG["Per-datatype harmonisation"]
  SOM["Somatic mutations"] --> AGG
  DRUG["Known drugs"] --> AGG
  RNA["Expression"] --> AGG
  PATH["Pathways"] --> AGG
  LIT["Literature"] --> AGG
  AGG --> WSUM["Weighted harmonic aggregation"]
  WSUM --> SCORE["Target-disease score in [0,1]"]
```

Aggregation has **diminishing returns**: the first few strong, independent lines
of evidence move the score a lot; additional weak strands add little. This
concave shape — confidence rising fast then saturating — is exactly what we want,
penalising single-source claims and rewarding convergent, orthogonal support.

```plot
{"title": "Diminishing returns of accumulating evidence", "xLabel": "number of independent evidence strands", "yLabel": "aggregated confidence score", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1-exp(-0.5*x)", "label": "aggregated score", "color": "#16a34a"}]}
```

**Next:** test the quantitative methods.
