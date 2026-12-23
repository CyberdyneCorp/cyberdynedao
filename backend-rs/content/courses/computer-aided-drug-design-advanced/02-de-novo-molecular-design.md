
# De novo molecular design

**De novo design** builds novel molecules to satisfy a target, rather than
screening existing libraries. Classical structure-based approaches (LUDI,
SPROUT) grow atoms or fragments inside a binding pocket to maximise predicted
interactions, while ligand-based methods evolve structures toward a
pharmacophore or QSAR objective.

The central challenge is **navigating chemical space** — estimated at $10^{60}$
drug-like molecules — toward regions that are simultaneously potent, selective,
**synthesisable** and developable. Genetic algorithms, fragment recombination
and Monte-Carlo tree search were early engines; today **generative models**
(next lesson) dominate. Crucial guards are **synthetic accessibility (SA)**
scoring and retrosynthesis prediction, so proposed molecules can actually be
made.

```mermaid
flowchart LR
  OBJ["Design objective (pocket / pharmacophore)"] --> GEN["Generate candidate structures"]
  GEN --> EVAL["Score: affinity, ADMET, SA"]
  EVAL --> SEL["Select best"]
  SEL --> GEN
  SEL --> OUT["Designed molecules"]
```

The accessible chemical space explodes combinatorially with building blocks, so
generation must be tightly steered by multi-objective scoring:

```plot
{"title": "Chemical space size vs building blocks", "xLabel": "building blocks used", "yLabel": "log10(reachable molecules)", "xRange": [1, 10], "yRange": [0, 12], "grid": true, "functions": [{"expr": "1.2*x", "label": "combinatorial explosion", "color": "#2563eb"}]}
```

**Next:** the generative AI models powering modern de novo design.
