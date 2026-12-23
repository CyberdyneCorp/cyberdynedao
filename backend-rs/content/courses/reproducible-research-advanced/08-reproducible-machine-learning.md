
# Reproducible machine learning

ML adds reproducibility hazards beyond ordinary code: large evolving datasets,
stochastic training, GPU non-determinism, and dozens of hyperparameters. A
reproducible ML project versions **all four** of code, data, environment and
the trained model.

```mermaid
flowchart LR
  Code[Code: Git] --> Exp[Experiment run]
  Data[Data: DVC + hash] --> Exp
  Cfg[Config: params.yaml + seed] --> Exp
  Env[Env: container/lock] --> Exp
  Exp --> Track[Track: MLflow run + metrics]
  Track --> Model[Versioned model + provenance]
```

Key tools and habits:

- **DVC (Data Version Control)** stores large data/models in remote storage
  while Git tracks lightweight pointers — so `git checkout` restores the matching
  data *and* model.
- **Experiment tracking** (MLflow, W&B) logs params, metrics, the Git SHA and
  artifacts for every run, making results comparable and auditable.
- **Determinism**: fix all seeds and enable deterministic kernels
  (`torch.use_deterministic_algorithms(True)`), accepting some speed cost.

Even with care, run-to-run accuracy varies; its spread shrinks roughly as
$1/\sqrt{n}$ as you average over $n$ seeds, which is why papers should report
mean ± std over several runs, not a single best number.

```plot
{"title": "Reported accuracy spread vs. number of seeds", "xLabel": "Number of seeds averaged", "yLabel": "Std of mean accuracy", "xRange": [1, 25], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/sqrt(x)", "label": "std of mean", "color": "#2563eb"}]}
```

**Next:** publishing reproducible, open research.
