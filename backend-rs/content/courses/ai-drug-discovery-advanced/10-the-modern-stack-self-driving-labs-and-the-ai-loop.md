# The modern stack: self-driving labs and the AI loop

The frontier integrates every piece into a closed **Design-Make-Test-Analyze
(DMTA)** loop, increasingly automated as a **self-driving lab**. Generative
design proposes molecules; property and ADMET models triage them; active
learning picks the batch; robotic synthesis and high-throughput assays measure
reality; results retrain the models. The loop tightens each cycle.

```mermaid
flowchart LR
  Gen[Generative design] --> Pred[Property/ADMET prediction]
  Pred --> AL[Active learning selection]
  AL --> Make[Automated synthesis]
  Make --> Test[High-throughput assay]
  Test --> Analyze[Analyze + retrain]
  Analyze --> Gen
```

Each turn of the loop should improve the best candidate, with diminishing
returns as chemistry is exhausted — making the **cost per cycle** the binding
constraint.

```plot
{"title": "Best candidate improves each DMTA cycle", "xLabel": "DMTA cycle", "yLabel": "best candidate quality", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "8*x/(2+x)/9", "label": "quality", "color": "#16a34a"}]}
```

The hard problems remain **causality** (does the target actually drive disease?),
**generalization** beyond known chemistry, and **trust** — clinicians and
regulators need calibrated, explainable predictions, not just high benchmark
scores. AI compresses the early funnel; biology and the clinic still gate the
finish.

**Next:** check your knowledge.
