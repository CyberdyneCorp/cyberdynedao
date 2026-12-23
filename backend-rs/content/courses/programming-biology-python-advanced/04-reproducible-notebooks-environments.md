
# Reproducible notebooks & environments

A result no one can rerun is not yet science. Two practices fix this.

**Jupyter notebooks** interleave code, output and prose, but they have a trap:
out-of-order execution. Discipline keeps them honest — restart-and-run-all
before sharing, and keep heavy steps in imported `.py` modules so the notebook
stays a thin narrative.

**Pinned environments** make the software stack reproducible. Capture exact
versions:

```bash
conda env export > environment.yml      # or
pip freeze > requirements.txt
```

```mermaid
flowchart LR
  A[raw data + seed] --> B[pinned environment]
  B --> C[notebook: restart & run all]
  C --> D[figures + tables]
  D --> E[version control: git]
  E --> F[anyone reruns -> same result]
```

Round out reproducibility with **version control** (git for code and notebooks),
**random seeds** (`np.random.seed(0)`) so stochastic steps repeat, and a
**README** describing how to run everything. The dependency chain matters: change
a library version and a result can silently shift.

The cost of *not* doing this compounds — irreproducible steps accumulate until a
project cannot be rerun at all, while disciplined projects stay reproducible
indefinitely:

```plot
{"title": "Reproducibility decays without discipline", "xLabel": "months since analysis", "yLabel": "chance it reruns", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "ad-hoc project", "color": "#dc2626"}]}
```

**Next:** scaling pipelines beyond a single notebook.
