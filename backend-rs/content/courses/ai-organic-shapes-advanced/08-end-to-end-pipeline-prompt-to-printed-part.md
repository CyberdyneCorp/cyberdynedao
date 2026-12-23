
# End-to-end pipeline: prompt to printed part

Putting it together: a modern organic-design workflow chains a **generative
model**, **physics-based optimisation**, **lattice infill**, **manufacturability
checks** and **slicing** into one loop — increasingly with a human or AI agent in
the loop selecting candidates.

```mermaid
flowchart LR
  PROMPT["Prompt / requirements + loads"] --> GEN["Generative model (diffusion) -> candidate forms"]
  GEN --> TO["Topology optimisation under loads"]
  TO --> LAT["Graded TPMS / lattice infill"]
  LAT --> CHK["Manufacturability + simulation check"]
  CHK -- fail --> GEN
  CHK -- pass --> SLICE["Orient + slice -> G-code"]
  SLICE --> PRINT["Print + post-process"]
```

The loop is a constrained optimisation: maximise stiffness-to-weight subject to
print constraints and a performance target. A simple driver that scores candidates
and keeps improving:

```python
import numpy as np

def evaluate(shape):
    # Toy objective: stiffness-to-mass, penalised by unsupported overhang area.
    stiffness = simulate_stiffness(shape)      # FE surrogate
    mass = shape.relative_density
    penalty = 5.0 * support_fraction(shape.normals)
    return stiffness / mass - penalty          # higher is better

def design_loop(generator, n_iter=30):
    best, best_score = None, -np.inf
    for i in range(n_iter):
        cand = generator.sample()              # diffusion / VAE proposal
        cand = topology_refine(cand)           # physics step
        cand = add_graded_lattice(cand)        # organic infill
        s = evaluate(cand)
        if s > best_score:
            best, best_score = cand, s
    return best, best_score
```

Across iterations the best score climbs and saturates as the design approaches a
manufacturable, lightweight optimum:

```plot
{"title": "Best design score vs pipeline iteration", "xLabel": "iteration", "yLabel": "stiffness-to-mass score (normalized)", "xRange": [0, 30], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1-exp(-0.18*x)", "label": "convergence to a print-ready optimum", "color": "#16a34a"}]}
```

The frontier: **multi-physics** objectives (stiffness + thermal + flow),
**differentiable** pipelines that backprop manufacturing cost into the generator,
and **agentic** design exploration — but the human still owns requirements,
validation and sign-off.

**Next:** final knowledge check across generative, optimisation and DfAM topics.
