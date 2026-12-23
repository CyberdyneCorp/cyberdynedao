
# Graph neural networks for molecules

Many biological objects are naturally **graphs**: a molecule is atoms (nodes)
joined by bonds (edges); a protein-protein interaction network and a metabolic
pathway are graphs too. A **graph neural network** (GNN) learns by **message
passing** — each node updates its representation by aggregating messages from
its neighbours:

$$h_v^{(k+1)}=\phi\!\Big(h_v^{(k)},\ \textstyle\sum_{u\in N(v)} \psi(h_u^{(k)})\Big)$$

After $k$ rounds, a node "sees" its $k$-hop neighbourhood. GNNs respect
**permutation invariance**: the prediction does not depend on arbitrary atom
ordering.

```mermaid
flowchart LR
  GRAPH["Molecular graph: atoms + bonds"] --> MP["Message passing layers"]
  MP --> POOL["Readout / pooling"]
  POOL --> PRED["Property: solubility, toxicity, binding"]
```

GNNs power molecular property prediction (MoleculeNet), drug-target interaction
and the antibiotic discovery work that found halicin. Adding more message-passing
layers grows the receptive field but risks **over-smoothing**, where node
representations converge and become indistinguishable:

```plot
{"title": "Over-smoothing with depth", "xLabel": "message-passing layers", "yLabel": "node distinctiveness", "xRange": [0,10], "yRange": [0,1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "distinctiveness", "color": "#dc2626"}]}
```

**Next:** protein language models.
