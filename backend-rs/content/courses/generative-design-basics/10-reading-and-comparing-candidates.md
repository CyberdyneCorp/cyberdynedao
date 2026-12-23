
# Reading and comparing candidates

A generative run hands you a gallery of candidates, each with metrics: mass,
maximum stress, displacement, **safety factor**, cost, manufacturing method. The
engineer's job is to *choose*. The key idea is that you cannot rank designs on one
number alone — you weigh competing objectives.

The honest way to compare is a **trade-off (Pareto) view**: plot one objective
against another. A design is **Pareto-optimal** (non-dominated) if no other
candidate is better in one objective without being worse in another. The frontier
of non-dominated designs is where good choices live.

```plot
{"title": "Trade-off frontier: mass vs compliance across candidates", "xLabel": "mass (kg)", "yLabel": "compliance (lower = stiffer)", "xRange": [1, 6], "yRange": [0, 3], "grid": true, "functions": [{"expr": "2.5/x", "label": "Pareto frontier - best trade-offs", "color": "#16a34a"}]}
```

A safety factor sanity-checks each candidate against its stress limit:

```python
def safety_factor(yield_stress, peak_stress):
    return yield_stress / peak_stress     # > 1 means it survives

candidates = [
    {"name": "A", "mass": 2.1, "peak_stress": 180.0},
    {"name": "B", "mass": 3.4, "peak_stress": 110.0},
    {"name": "C", "mass": 2.7, "peak_stress": 140.0},
]
yield_al = 250.0   # MPa (e.g. 6061-T6 aluminium)
for c in candidates:
    sf = safety_factor(yield_al, c["peak_stress"])
    print(c["name"], "mass", c["mass"], "SF", round(sf, 2), "ok" if sf >= 1.5 else "REJECT")
```

```mermaid
flowchart LR
  GALLERY["Candidate gallery + metrics"] --> FILTER["Filter by constraints - SF >= 1.5"]
  FILTER --> PARETO["Plot trade-offs - Pareto view"]
  PARETO --> CHOICE["Pick a non-dominated design"]
  CHOICE --> REFINE["Refine + validate in CAD/FEA"]
```

Filter out the infeasible (safety factor too low), then choose from the frontier
according to what the project values — lightness, cost or stiffness.

**Next:** check your understanding of generative-design fundamentals.
