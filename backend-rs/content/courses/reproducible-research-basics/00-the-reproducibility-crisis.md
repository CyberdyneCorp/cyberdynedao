
# The reproducibility crisis

A result is **reproducible** if someone else (or future you) can re-run your
code on your data and obtain the *same* numbers. Surveys — including the 2016
*Nature* poll of 1,576 researchers — found that over 70% had failed to
reproduce another scientist's experiments, and more than half could not
reproduce their own. In computation the leading causes are mundane: lost
scripts, undocumented manual steps, uncontrolled software versions, and data
that drifts.

A useful ladder of goals:

```mermaid
flowchart LR
  A[Reproducible: same data + same code -> same result] --> B[Replicable: new data + same method -> consistent result]
  B --> C[Reusable: others can adapt your code and data]
```

The payoff compounds: as the share of analysis steps you automate rises, the
fraction you can faithfully re-run climbs toward 1.

```plot
{"title": "Reproducibility vs. automation", "xLabel": "Steps automated (fraction)", "yLabel": "Reproducible result probability", "xRange": [0, 1], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+0.15)", "label": "P(reproduce)", "color": "#2563eb"}]}
```

Reproducibility is not perfectionism — it is the minimum standard that lets
science self-correct.

**Next:** version control with Git.
