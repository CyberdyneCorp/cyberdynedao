
# Bootstrap support and model selection

A single best tree says nothing about *confidence*. The **nonparametric
bootstrap** resamples alignment columns with replacement to build many
**pseudo-replicate** datasets, infers a tree from each, and reports for every clade
the percentage of replicates that recover it — the **bootstrap support**. Values
above ~70–80% are conventionally treated as well supported. Modern tools use the
faster **ultrafast bootstrap** (UFBoot) and the **SH-aLRT** branch test.

Choosing the substitution model is itself a statistical problem. Nested models are
compared with the **likelihood-ratio test (LRT)**: $2(\ln L_1 - \ln L_0)$ is
$\chi^2$-distributed under the simpler model. Non-nested models are ranked by the
**Akaike Information Criterion**, $AIC = 2k - 2\ln L$, or the **Bayesian
Information Criterion**, $BIC = k\ln n - 2\ln L$, both penalizing parameter count
$k$. ModelTest-NG and IQ-TREE's ModelFinder automate this.

```plot
{"title": "AIC trades fit against parameter count", "xLabel": "number of parameters k", "yLabel": "AIC (lower is better)", "xRange": [1, 12], "yRange": [0, 40], "grid": true, "functions": [{"expr": "2*x + 30*exp(-0.5*x)", "label": "AIC = 2k - 2lnL", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  DATA["Alignment"] --> MF["ModelFinder: fit candidate models"]
  MF --> SCORE["Rank by AIC/BIC"]
  SCORE --> BEST["Best-fit model"]
  BEST --> ML["ML tree + UFBoot support"]
```

**Next:** consolidate the core quantitative methods.
