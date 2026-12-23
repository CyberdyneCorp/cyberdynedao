
# Among-site rate variation and the gamma model

Real sequences do not evolve uniformly: some sites are highly constrained
(active-site residues, rRNA stems) and barely change, while others are nearly
free. Ignoring this **among-site rate variation (ASRV)** biases branch lengths and
topology. The standard fix multiplies the rate matrix by a site-specific rate $r$
drawn from a **gamma distribution** with mean 1 and shape parameter $\alpha$.

A small $\alpha$ (< 1) means strong rate heterogeneity — most sites slow, a few
fast (an L-shaped density); a large $\alpha$ approaches rate homogeneity. Because
integrating over a continuous gamma is costly, software (PhyML, RAxML, IQ-TREE)
uses a **discrete-gamma** approximation with typically four rate categories
("+G"). A separate **proportion of invariant sites** ("+I") models sites that
never change.

```plot
{"title": "Gamma rate density (shape controls heterogeneity)", "xLabel": "site rate r", "yLabel": "density", "xRange": [0, 4], "yRange": [0, 1.2], "grid": true, "functions": [{"expr": "x*exp(-2*x)*4", "label": "alpha=2 (mild)", "color": "#2563eb"}, {"expr": "exp(-x)", "label": "alpha=1 (strong)", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  Q["Base rate matrix Q"] --> CAT["Discrete-gamma categories (+G)"]
  CAT --> INV["Invariant-sites fraction (+I)"]
  INV --> LIK["Per-site likelihood mixture"]
```

The model name "GTR+G+I" thus reads: general substitution process, gamma rate
variation, plus an invariant class — a sensible default for many nucleotide data.

**Next:** computing the likelihood of a tree.
