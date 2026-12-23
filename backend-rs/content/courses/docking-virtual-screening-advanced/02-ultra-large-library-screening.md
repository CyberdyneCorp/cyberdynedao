
# Ultra-large library screening

Make-on-demand chemical spaces such as **Enamine REAL** now exceed tens of billions
of synthesisable molecules — far more than can be docked one by one. Two ideas make
this tractable. First, **massive parallelism**: docking embarrassingly parallel
campaigns on HPC/GPU (e.g. VirtualFlow, the 2019 docking of ~1 billion molecules)
to find chemotypes that classic million-compound screens miss.

```plot
{"title": "Brute-force docking cost grows linearly with library size", "xLabel": "library size (billions)", "yLabel": "compute (arbitrary)", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "x", "label": "dock every molecule", "color": "#dc2626"}, {"expr": "log(1+x)*2", "label": "active-learning subset", "color": "#16a34a"}]}
```

Second, **active-learning / surrogate** strategies (e.g. **MolPAL**, deep docking)
dock a small sample, train a fast ML model to predict docking score from structure,
use it to triage the full space, and dock only the most promising — cutting cost by
orders of magnitude while recovering most top hits.

```mermaid
flowchart LR
  SPACE["10^9-10^11 molecules"] --> SAMP["Dock a sample"]
  SAMP --> MODEL["Train surrogate model"]
  MODEL --> PRED["Predict scores for all"]
  PRED --> SEL["Dock only top candidates"]
  SEL --> SAMP
```

Scale also amplifies error: with billions of compounds, even a tiny false-positive
rate yields many garbage top hits, so **rescoring** and careful pose inspection of
the final shortlist are essential.

**Next:** combining and re-ranking scores for reliability.
