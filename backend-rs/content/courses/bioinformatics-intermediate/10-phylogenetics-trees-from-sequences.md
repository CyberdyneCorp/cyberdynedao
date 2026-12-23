
# Phylogenetics: trees from sequences

**Phylogenetics** infers evolutionary relationships as a **tree** whose leaves
are taxa and whose internal nodes are common ancestors. The input is usually an
MSA; the output is a tree with branch lengths proportional to evolutionary
change.

Three method families dominate:

- **Distance-based** (e.g. neighbor-joining): convert the MSA to a pairwise
  distance matrix, then build a tree that fits it.
- **Maximum parsimony**: prefer the tree requiring the fewest mutations.
- **Maximum likelihood / Bayesian** (RAxML, IQ-TREE, MrBayes): score trees under
  an explicit substitution model (e.g. Jukes-Cantor, GTR).

```mermaid
flowchart LR
  MSA["Multiple alignment"] --> MODEL["Substitution model"]
  MODEL --> SEARCH["Tree search"]
  SEARCH --> SUPPORT["Bootstrap support"]
  SUPPORT --> TREE["Phylogenetic tree"]
```

Observed differences saturate over time: as positions mutate repeatedly,
apparent distance plateaus below the true number of substitutions. Correction
models (e.g. Jukes-Cantor) recover true distance from a saturating observed
curve:

```plot
{"title": "Observed vs true evolutionary distance (saturation)", "xLabel": "true substitutions per site", "yLabel": "observed fraction different", "xRange": [0, 5], "yRange": [0, 1], "grid": true, "functions": [{"expr": "0.75*(1 - exp(-x))", "label": "Jukes-Cantor curve", "color": "#2563eb"}]}
```

**Bootstrapping** resamples alignment columns to estimate branch support.

**Next:** check your understanding of the core methods.
