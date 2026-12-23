
# Natural selection and adaptation

Darwin's argument is a logical syllogism. Given (1) heritable variation, (2) more
offspring than can survive, and (3) variation in **fitness** — the expected
number of surviving, reproducing offspring — then the alleles of the fitter
variants increase in frequency. This is **natural selection**.

Selection is the only evolutionary force that reliably builds **adaptation**:
traits that improve survival and reproduction in a given environment. It is not
random — but it has no foresight. It works on what is available, producing
"good enough" solutions full of historical constraints (the vertebrate eye's
blind spot, the recurrent laryngeal nerve).

```mermaid
flowchart LR
  VAR["Heritable variation"] --> COMP["Overproduction + competition"]
  COMP --> DIFF["Differential survival/reproduction (fitness)"]
  DIFF --> SHIFT["Allele frequency shift"]
  SHIFT --> ADAPT["Adaptation"]
```

Selection comes in modes. **Directional** selection favours one extreme (peppered
moths darkening with soot). **Stabilizing** selection favours the mean (human
birth weight). **Disruptive** selection favours both extremes. A simple way to
see directional selection on an allele is **logistic spread**: a favoured allele
rises slowly, accelerates, then saturates near fixation.

```plot
{"title": "Spread of a beneficial allele over time", "xLabel": "generations", "yLabel": "allele frequency", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "frequency of favoured allele", "color": "#16a34a"}]}
```

**Next:** the four forces that change allele frequencies.
