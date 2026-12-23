
# Benchmarking, validation and deployment

Generative chemistry is littered with impressive-looking but unverifiable
claims, so **rigorous benchmarking** is essential. Standard suites —
**GuacaMol** and **MOSES** — report **validity**, **uniqueness**, **novelty**,
**Fréchet ChemNet Distance (FCD)** (distributional similarity to real
molecules), **scaffold diversity** and goal-directed optimization scores.

Beyond metrics, watch for failure modes: **mode collapse** (low uniqueness),
**memorization** (low novelty), and **reward hacking** (high in-silico score,
nonsense chemistry). The only decisive validation is the **make–test loop** —
synthesizing and assaying top candidates, ideally in a **closed-loop /
self-driving lab** where results feed back into the model.

```mermaid
flowchart LR
  MODEL["Generative model"] --> METRICS["Benchmarks: validity, FCD, novelty"]
  METRICS --> FILTER["Filter & prioritize"]
  FILTER --> MAKE["Synthesize"]
  MAKE --> TEST["Assay / measure"]
  TEST -->|active-learning feedback| MODEL
```

Honest reporting also means **proper baselines** (a tuned random/enumeration
baseline often beats flashy models) and **held-out** novelty checks against the
training set. As candidates pass each filter the count drops sharply — the
funnel from millions generated to a handful synthesized is steep, which is
exactly why upstream model quality matters.

```plot
{"title": "Candidate attrition through the design funnel", "xLabel": "filter stage", "yLabel": "fraction surviving", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "surviving fraction", "color": "#16a34a"}]}
```

**Next:** prove your mastery of the state of the art.
