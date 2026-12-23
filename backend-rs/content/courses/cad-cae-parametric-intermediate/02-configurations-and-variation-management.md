
# Configurations and variation management

A **configuration** is a saved state of a model — a set of dimension values,
suppression states and properties — stored inside one document. Configurations
manage *intentional* variation: machined-vs-cast versions, simplified
representations for large assemblies, or stages of a process.

The engineering payoff is **reuse**: parts that share 90% of their definition
should share one model. But configurations add management cost — too many, and
the document becomes hard to maintain. There is a sweet spot between *too many
separate files* and *too many configurations crammed in one file*.

```plot
{"title": "Maintenance cost vs configurations per model", "xLabel": "configurations in one document", "yLabel": "relative maintenance cost", "xRange": [1, 30], "yRange": [0, 5], "grid": true, "functions": [{"expr": "3/x + 0.12*x", "label": "total cost (reuse vs bloat)", "color": "#dc2626"}]}
```

The cost curve has a minimum: few configs waste reuse, many configs bloat the
file. Differentiating $3/x + 0.12x$ and setting it to zero gives the optimum
near $x = \sqrt{3/0.12} \approx 5$ configurations.

```python
import numpy as np

def maintenance_cost(n, reuse=3.0, bloat=0.12):
    return reuse / n + bloat * n

n = np.arange(1, 16)
best = n[np.argmin(maintenance_cost(n))]
print(best)    # ~5 configurations minimizes the toy cost model
```

```mermaid
flowchart TB
  MODEL["Single document"] --> CFG["Configurations"]
  CFG --> MACH["Machined variant"]
  CFG --> CAST["Cast variant"]
  CFG --> SIMP["Simplified - large-assembly rep"]
  CFG --> PROC["In-process stage"]
```

**Next:** building assemblies from the top down with a controlling skeleton.
