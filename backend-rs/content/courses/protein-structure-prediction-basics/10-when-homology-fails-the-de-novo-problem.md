
# When homology fails: the de novo problem

Homology modeling works only when a usable template exists. For many sequences —
novel folds, fast-evolving proteins, the **twilight zone** — sequence search
finds nothing reliable. These cases require **template-free** (de novo / ab
initio) prediction, which must search conformational space guided by an energy
function rather than copying a known fold.

Classic approaches like **Rosetta** assemble short backbone **fragments** drawn
from the PDB and use Monte Carlo sampling plus a physics- and statistics-based
scoring function to find low-energy conformations. This is computationally
expensive and historically limited to small proteins, motivating the
coevolution and deep-learning ideas in later courses.

```mermaid
flowchart TB
  SEQ["Sequence, no template"] --> FRAG["Fragment libraries"]
  FRAG --> MC["Monte Carlo sampling"]
  MC --> SCORE["Energy scoring"]
  SCORE --> DECOY["Decoy structures"]
  DECOY --> SELECT["Select lowest energy"]
```

Sampling many random starts produces a distribution of model qualities; the best
of N samples improves with more sampling but with diminishing returns:

```plot
{"title": "Best model quality vs sampling effort", "xLabel": "samples (x100)", "yLabel": "fraction near-native", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+2)", "label": "near-native fraction", "color": "#16a34a"}]}
```

**Next:** check your understanding of the fundamentals.
