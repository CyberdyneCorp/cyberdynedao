
# Target validation, safety and reverse translation

A prioritised target must be **validated** before heavy investment.
**Genetic validation** perturbs the target (CRISPR knockout, knock-in,
degron, siRNA) and checks the disease phenotype reverses; **pharmacological
validation** uses tool compounds and tests that the effect tracks **target
engagement** (CETSA, occupancy assays), guarding against off-target artefacts.
**Orthogonal** evidence across systems — cell lines, organoids, animal models,
human genetics — converging on the same conclusion is the gold standard.

Equally important is **safety**: human **loss-of-function** variants (gnomAD)
that abolish the gene without harm are reassuring; essential or constrained genes
warn of toxicity. **On-target toxicity** is predicted from the target's
expression in vital tissues, and **selectivity** from off-target binding profiles.

```mermaid
flowchart LR
  CAND["Prioritised target"] --> GEN["Genetic perturbation"]
  CAND --> PHARM["Tool compound + engagement"]
  GEN --> ORTH["Orthogonal model convergence"]
  PHARM --> ORTH
  ORTH --> SAFE["Safety: LoF tolerance, expression, selectivity"]
  SAFE --> GO{"Progress?"}
  GO -->|yes| LEAD["Hit-to-lead"]
  GO -->|no| BACK["Reverse-translate / deprioritise"]
```

**Reverse translation** closes the loop: clinical failures and human data feed
back to refine which evidence actually predicts success. The probability of
clinical success rises with the number of *independent, orthogonal* validation
lines — diminishing returns again, but each early strand removes substantial
risk.

```plot
{"title": "Probability of success vs orthogonal validation lines", "xLabel": "number of orthogonal validation lines", "yLabel": "probability of clinical success", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1-exp(-0.4*x)", "label": "P(success)", "color": "#16a34a"}]}
```

**Next:** test the state-of-the-art material.
