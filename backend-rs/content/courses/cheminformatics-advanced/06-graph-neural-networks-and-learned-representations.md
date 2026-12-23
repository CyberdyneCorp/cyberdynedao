
# Graph neural networks and learned representations

Fixed fingerprints encode *predefined* features; **graph neural networks
(GNNs)** instead *learn* a representation directly from the molecular graph. A
**message-passing neural network (MPNN)** repeatedly updates each atom's vector
by aggregating messages from its bonded neighbours; after $k$ rounds an atom's
embedding summarises its $k$-hop environment — a learned, differentiable analogue
of circular (ECFP) fingerprints. A **readout** pools atom vectors into one
molecule vector for prediction.

```mermaid
flowchart LR
  A[Molecular graph] --> B[Atom & bond features]
  B --> C[Message passing x k]
  C --> D[Atom embeddings]
  D --> E[Readout / pooling]
  E --> F[Property prediction]
```

Influential architectures include **D-MPNN** (Chemprop, message passing on
directed bonds), **graph attention** variants, and large **pretrained**
molecular transformers on SMILES. They often beat descriptor models when data
is plentiful, but offer less interpretability and can extrapolate poorly outside
the training distribution.

Their advantage grows with dataset size: with few labelled molecules a simple
ECFP + random-forest model wins, but learned representations overtake it as data
scales — a classic learning-curve crossover.

```plot
{"title": "Model accuracy vs training-set size", "xLabel": "training data (scaled)", "yLabel": "relative accuracy", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "GNN learning curve", "color": "#2563eb"}]}
```

**Next:** generating new molecules with generative models.
