
# Bias, validation and applied pipelines

Virtual screening is easy to fool yourself with. **Analogue/decoy bias**: if decoys
differ from actives in trivial properties (size, charge), any method "works".
**Y-randomisation** and property-matched decoys (DUD-E, DEKOIS, MUV) guard against
this. **Data leakage**: overlapping train/test targets inflate ML metrics; use
**time-split** or **target-clustered** splits. **Pose vs affinity**: a method good
at geometry need not rank affinities, so validate the property you actually care
about.

```mermaid
flowchart TB
  VS["Virtual screen"] --> PROSP["Prospective validation\n(experimental hit rate)"]
  VS --> CTRL["Controls:\nDUD-E, y-randomisation"]
  VS --> SPLIT["Honest splits:\ntime / target clusters"]
  PROSP --> DECISION["Trust pipeline?"]
  CTRL --> DECISION
  SPLIT --> DECISION
```

The decisive test is **prospective**: predictions made *before* experiments, then
the predicted top compounds assayed. A realistic structure-based screen might lift
the experimental hit rate from a baseline of ~1% to 5-20% — a large practical gain
even if absolute accuracy is modest.

```plot
{"title": "Experimental hit rate: random vs enriched screen", "xLabel": "compounds tested (top k)", "yLabel": "cumulative hit rate", "xRange": [0, 10], "yRange": [0, 0.3], "grid": true, "functions": [{"expr": "0.2*exp(-0.3*x)", "label": "enriched screen", "color": "#16a34a"}, {"expr": "0.01+0*x", "label": "random baseline", "color": "#dc2626"}]}
```

A mature applied pipeline therefore funnels: filter, dock, consensus/rescore,
cluster by chemotype, expert-inspect interactions, and order a chemically diverse
shortlist for assay — feeding confirmed hits back into model retraining.

**Next:** you have completed the Molecular Docking & Virtual Screening track.
