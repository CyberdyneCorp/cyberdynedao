
# Maximum likelihood and tree search

**Maximum likelihood (ML)** chooses the tree (topology + branch lengths) that
maximizes the probability of the observed alignment under the substitution model.
For one site, **Felsenstein's pruning algorithm** computes the likelihood by a
post-order pass, combining the **conditional likelihoods** of subtrees via the
transition probabilities $P(t)=e^{Qt}$; assuming sites are independent, the
log-likelihood sums over sites.

The number of possible **unrooted topologies** explodes super-exponentially —
$(2n-5)!!$ for $n$ taxa — so exhaustive search is impossible beyond a handful of
taxa. ML software optimizes branch lengths and model parameters numerically, then
**heuristically rearranges** the topology: Nearest-Neighbor Interchange (**NNI**),
Subtree Pruning and Regrafting (**SPR**), and Tree Bisection and Reconnection
(**TBR**), keeping moves that raise the likelihood.

```plot
{"title": "Topology count grows super-exponentially", "xLabel": "number of taxa n", "yLabel": "log10(number of unrooted trees)", "xRange": [4, 20], "yRange": [0, 22], "grid": true, "functions": [{"expr": "log(1)/log(10) + (x-3)*log(2*x-5)/log(10)", "label": "approx log10 count", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  START["Starting tree (NJ/parsimony)"] --> OPT["Optimize branch lengths + model"]
  OPT --> MOVE["Propose NNI/SPR/TBR rearrangement"]
  MOVE -->|higher likelihood| OPT
  MOVE -->|no improvement| BEST["ML tree"]
```

Fast modern engines — **RAxML**, **PhyML**, **IQ-TREE** — combine these moves with
clever caching to analyse thousands of taxa.

**Next:** quantifying confidence in the inferred tree.
