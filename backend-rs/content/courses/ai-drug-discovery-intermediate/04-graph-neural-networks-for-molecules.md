# Graph neural networks for molecules

Fingerprints are fixed; a **graph neural network (GNN)** learns the molecular
representation end-to-end. A molecule is a graph: atoms are nodes (with features
like element and charge), bonds are edges.

GNNs use **message passing**: each node updates its embedding $h_v$ by
aggregating messages from neighbors $\mathcal{N}(v)$ over $T$ rounds,

$$h_v^{(t+1)} = \text{UPDATE}\!\left(h_v^{(t)},\ \sum_{u \in \mathcal{N}(v)} \text{MSG}\big(h_u^{(t)}, e_{uv}\big)\right)$$

After $T$ rounds a **readout** pools all node embeddings into a single molecular
vector for prediction. Each round widens the receptive field, so the number of
rounds controls how large a substructure each atom "sees".

```plot
{"title": "Receptive field grows with message-passing rounds", "xLabel": "rounds T", "yLabel": "atoms reached (norm.)", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1/(1+(3/x)^2)", "label": "coverage", "color": "#16a34a"}]}
```

```mermaid
flowchart LR
  G[Molecular graph] --> MP[Message passing x T]
  MP --> RO[Readout / pooling]
  RO --> MLP[MLP head]
  MLP --> Y[Property prediction]
```

Frameworks like **DGL-LifeSci**, **PyTorch Geometric** and **Chemprop** (D-MPNN)
make GNNs practical; Chemprop is a strong default for property prediction.

**Next:** searching huge libraries with virtual screening.
