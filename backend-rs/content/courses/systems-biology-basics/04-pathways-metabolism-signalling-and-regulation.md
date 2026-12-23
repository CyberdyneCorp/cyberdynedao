
# Pathways: metabolism, signalling and regulation

A **pathway** is a curated chain of reactions or interactions achieving a
function. **Metabolic pathways** (glycolysis, the TCA cycle) convert substrates
to products through ordered enzyme steps, channelling matter and energy.
**Signalling pathways** (the MAPK cascade, PI3K/AKT) transmit a signal from a
membrane receptor to the nucleus, often *amplifying* it through successive
phosphorylations. **Regulatory pathways** control gene expression in response.

Pathways are not isolated lines; they branch and cross-talk, forming the network
of the previous lesson. Curated resources — **KEGG**, **Reactome**, **WikiPathways**
— encode them in machine-readable form so they can be analysed and modelled.

```mermaid
flowchart LR
  R["Receptor"] --> RAS["RAS"]
  RAS --> RAF["RAF"]
  RAF --> MEK["MEK"]
  MEK --> ERK["ERK"]
  ERK --> TF["Gene expression"]
```

A multi-step cascade amplifies and *sharpens* the response: the output becomes a
steep, switch-like function of the stimulus rather than a gentle line:

```plot
{"title": "Signalling cascade sharpens the dose response", "xLabel": "stimulus", "yLabel": "active output", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "sigmoidal output", "color": "#16a34a"}]}
```

**Next:** the recurring wiring patterns inside these networks.
