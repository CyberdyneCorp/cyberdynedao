
# From single docking to screening

**Virtual screening (VS)** applies docking (or faster filters) to a **library** of
many candidate molecules to prioritise a few for experimental testing. The aim is
not perfect affinity prediction but **enrichment** — getting true binders to float
to the top of the ranked list.

```mermaid
flowchart LR
  LIB["Compound library"] --> FILT["Filters:\nLipinski, PAINS, ADMET"]
  FILT --> PREP["3D prep + tautomers"]
  PREP --> DOCK["Dock + score"]
  DOCK --> RANK["Rank + select top k"]
  RANK --> ASSAY["Experimental assay"]
```

Before docking, cheap **filters** prune the library: physicochemical rules such as
**Lipinski's rule of five**, removal of reactive or promiscuous **PAINS**
substructures, and rough ADMET checks. This both saves compute and removes
implausible chemistry.

We judge a screen by how much it **enriches** actives near the top of the list. The
**enrichment factor** at the top $x\%$ compares the hit rate there to random
selection:

$$\text{EF}_{x\%} = \frac{\text{actives in top } x\% / \text{compounds in top } x\%}{\text{total actives}/\text{total compounds}}$$

```plot
{"title": "Cumulative actives found vs library fraction screened", "xLabel": "fraction of library screened", "yLabel": "fraction of actives found", "xRange": [0, 1], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1-exp(-4*x)", "label": "good screen (enriched)", "color": "#16a34a"}, {"expr": "x", "label": "random", "color": "#dc2626"}]}
```

A perfect screen finds all actives in a tiny fraction of the library; a useless one
follows the diagonal. The Advanced course makes this rigorous with ROC/AUC and
covers high-throughput and AI methods.

**Next:** the Advanced course — high-throughput screening, consensus and ML scoring.
