
# Automated evaluation and candidate selection

A modern pipeline can emit dozens of candidates per hour; the bottleneck moves to
**evaluation and selection**. The goal is to score every candidate consistently,
discard the infeasible, and rank the rest by the project's true priorities — with
the human deciding from a short, defensible list rather than a flood.

A robust selection scheme: (1) **screen** on hard constraints (safety factor,
keep-out, manufacturability); (2) compute the **Pareto front** of the survivors;
(3) score front members with a **weighted/normalized** preference or a
**TOPSIS**-style distance to the ideal point. Normalizing each metric to $[0,1]$
keeps incomparable units (kg, MPa, $) on equal footing:

$$\tilde{m}_i = \frac{m_i - m_{\min}}{m_{\max} - m_{\min}}, \qquad
\text{score} = \sum_i w_i\,\tilde{m}_i,\;\; \sum_i w_i = 1.$$

As the candidate pool grows, the *quality* of the best feasible design keeps
improving but with diminishing returns — so a sensible pipeline caps generation
when the front stops advancing:

```plot
{"title": "Best feasible design quality vs candidates evaluated", "xLabel": "candidates evaluated", "yLabel": "best feasible quality (relative)", "xRange": [0, 60], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1 - exp(-0.08*x)", "label": "diminishing returns", "color": "#16a34a"}]}
```

```python
import numpy as np

def select(candidates, weights, sf_min=1.5):
    # Screen on safety factor, then rank survivors by normalized weighted score
    feasible = [c for c in candidates if c["sf"] >= sf_min]
    if not feasible:
        return None
    M = np.array([[c["mass"], c["compliance"], c["cost"]] for c in feasible], float)
    # minimize each metric -> normalize then invert so higher score = better
    norm = (M - M.min(0)) / (M.ptp(0) + 1e-12)
    score = 1.0 - norm @ np.array(weights)
    best = feasible[int(np.argmax(score))]
    return best["name"], round(float(score.max()), 3)

cands = [
    {"name": "A", "mass": 2.1, "compliance": 2.0, "cost": 30, "sf": 1.8},
    {"name": "B", "mass": 3.4, "compliance": 1.2, "cost": 22, "sf": 2.1},
    {"name": "C", "mass": 2.7, "compliance": 1.6, "cost": 41, "sf": 1.3},
]
print(select(cands, weights=[0.5, 0.3, 0.2]))   # screens C out, ranks A vs B
```

```mermaid
flowchart LR
  POOL["Candidate pool + metrics"] --> SCREEN["Screen - hard constraints"]
  SCREEN --> PF["Pareto front of survivors"]
  PF --> SCORE["Normalize + weighted score / TOPSIS"]
  SCORE --> SHORT["Short list for the engineer"]
  SHORT --> DECIDE["Human decision + final validation"]
```

The pipeline automates the grind — simulate, screen, rank — and reserves judgment
for the human, who chooses among a few well-characterized, validated designs.

**Next:** check your understanding of AI-driven generative design.
