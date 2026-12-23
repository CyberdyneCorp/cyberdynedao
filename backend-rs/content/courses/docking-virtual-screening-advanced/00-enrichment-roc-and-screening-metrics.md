
# Enrichment, ROC and screening metrics

A virtual screen is a **ranking** problem: we want actives near the top. The
**enrichment factor** $\text{EF}_{x\%}$ measures the hit rate in the top fraction
relative to random, but it depends on the chosen cutoff and on the active/decoy
ratio. The **ROC curve** plots true-positive rate against false-positive rate
across all thresholds; its area, **AUC**, is threshold-free (0.5 = random, 1.0 =
perfect).

```plot
{"title": "ROC curves: good screen vs random", "xLabel": "false positive rate", "yLabel": "true positive rate", "xRange": [0, 1], "yRange": [0, 1], "grid": true, "functions": [{"expr": "sqrt(x)*(2-x)/1.0", "label": "good (high AUC)", "color": "#16a34a"}, {"expr": "x", "label": "random (AUC 0.5)", "color": "#dc2626"}]}
```

Because hits are usually wanted from the *very top* of the list, **early
-recognition** metrics matter more than global AUC. The **BEDROC** and **RIE**
metrics weight early ranks exponentially; the **log-AUC** emphasises the
small-false-positive region.

```mermaid
flowchart LR
  RANK["Ranked screen output"] --> EF["EF at top x%"]
  RANK --> ROC["ROC / AUC"]
  RANK --> EARLY["Early recognition:\nBEDROC, RIE, logAUC"]
```

Decoys must be chosen carefully: property-matched but topologically distinct
decoys (as in **DUD-E** / **DEKOIS**) avoid trivial separation by molecular weight
and inflate-then-deflate the apparent performance honestly.

**Next:** screening libraries that reach into the billions.
