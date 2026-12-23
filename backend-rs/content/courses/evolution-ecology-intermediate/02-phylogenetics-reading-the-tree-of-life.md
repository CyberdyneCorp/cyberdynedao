
# Phylogenetics: reading the tree of life

A **phylogeny** is a hypothesis of evolutionary relationships, drawn as a tree
whose tips are taxa, internal nodes are common ancestors, and branch lengths can
encode time or change. Groups are defined by **shared derived characters**
(synapomorphies); a valid **clade** (monophyletic group) contains an ancestor and
all its descendants.

```mermaid
flowchart LR
  ROOT["Root: common ancestor"] --> N1["Node A"]
  ROOT --> OUT["Outgroup"]
  N1 --> T1["Taxon 1"]
  N1 --> N2["Node B"]
  N2 --> T2["Taxon 2"]
  N2 --> T3["Taxon 3"]
```

Trees are inferred from aligned molecular sequences by several criteria.
**Maximum parsimony** picks the tree needing the fewest changes. **Distance**
methods (neighbour-joining) cluster by pairwise divergence. **Maximum likelihood**
and **Bayesian** methods evaluate trees under an explicit substitution model
(e.g. Jukes-Cantor, GTR). **Bootstrapping** resamples sites to attach support
values to branches. Because multiple substitutions hide at the same site,
observed differences saturate: the true number of substitutions grows while
observed identity plateaus, the central correction all models apply.

```plot
{"title": "Observed vs true substitutions (multiple-hit saturation)", "xLabel": "true substitutions per site", "yLabel": "observed differences", "xRange": [0, 6], "yRange": [0, 1], "grid": true, "functions": [{"expr": "(3/4)*(1-exp(-x))", "label": "observed (Jukes-Cantor)", "color": "#dc2626"}]}
```

**Next:** how one species becomes two.
