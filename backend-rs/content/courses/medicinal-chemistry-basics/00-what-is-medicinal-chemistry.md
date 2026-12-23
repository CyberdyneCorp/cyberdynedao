
# What is medicinal chemistry?

**Medicinal chemistry** is the discipline that designs, synthesizes and optimizes
molecules that modulate a biological target to treat disease. It sits at the
intersection of organic chemistry, pharmacology and structural biology: a
medicinal chemist must reason simultaneously about *synthesis* (can we make it?),
*potency* (does it hit the target?) and *drug-likeness* (will it survive the body
and reach the site of action?).

The journey from idea to medicine is long and attritional. A typical pipeline
runs **target identification → hit discovery (screening) → hit-to-lead → lead
optimization → preclinical → clinical phases I–III → approval**. Of thousands of
compounds made, perhaps one reaches patients, and the process spans ~10–15 years.
Because attrition compounds at every stage, the surviving fraction decays roughly
exponentially across the funnel:

```plot
{"title": "Compound attrition across the discovery funnel", "xLabel": "pipeline stage", "yLabel": "fraction surviving", "xRange": [0, 8], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "exp(-0.6*x)", "label": "survival", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  TI["Target ID"] --> HIT["Hit discovery"]
  HIT --> H2L["Hit-to-lead"]
  H2L --> LO["Lead optimization"]
  LO --> PRE["Preclinical"]
  PRE --> CLIN["Clinical I-III"]
  CLIN --> APP["Approval"]
```

**Next:** the rules of thumb that predict whether a molecule can be a drug.
