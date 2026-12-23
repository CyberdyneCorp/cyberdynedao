
# Pitfalls: reproducibility, bias and validation

Many published biomedical ML results fail to replicate. The recurring causes are
avoidable. **Data leakage** — features that encode the label, or preprocessing
before splitting — is the most common and inflates accuracy spectacularly.
**Batch effects** let a model learn the scanner or sequencing centre instead of
biology; the fix is to split by **batch/site** and adjust for confounders.

```mermaid
flowchart TB
  PIT["ML pitfalls in biology"] --> LEAK["Data leakage"]
  PIT --> BATCH["Batch / site confounding"]
  PIT --> SMALL["Tiny samples, no external test"]
  PIT --> SUBGROUP["Unequal subgroup performance"]
  LEAK --> FIX["External validation, leakage audits"]
  BATCH --> FIX
  SMALL --> FIX
  SUBGROUP --> FIX
```

**Dataset bias** harms fairness: a model trained on one population may
underperform on under-represented groups, so report **subgroup metrics**.
Reproducibility demands versioned data and code, fixed random seeds, reporting
checklists (TRIPOD-AI, CLAIM) and, above all, **external validation** on an
independent cohort. Optimistic single-cohort estimates regress toward reality
when tested externally — the gap is the price of every shortcut taken:

```plot
{"title": "Performance gap grows with shortcuts taken", "xLabel": "number of methodological shortcuts", "yLabel": "internal-minus-external AUROC gap", "xRange": [0, 6], "yRange": [0, 0.5], "grid": true, "functions": [{"expr": "0.45*(1 - exp(-0.6*x))", "label": "optimism vs reality", "color": "#dc2626"}]}
```

**Next:** test your command of state-of-the-art ML in biology.
