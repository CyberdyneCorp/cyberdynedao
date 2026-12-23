# Machine learning for property and reaction prediction

Once molecules are vectors or graphs, machine learning can **predict what
they will do** - long before you synthesize or test them. This is the
engine of modern discovery: score millions of candidates in silico, then
make only the promising few.

**Property prediction** (a **QSAR/QSPR** task - quantitative structure-
activity/property relationship) maps a structure to a number or class:

- **Physicochemical** - solubility, logP, melting point, boiling point.
- **ADMET** - absorption, distribution, metabolism, excretion, toxicity;
  the drug-likeness properties that decide whether a molecule can be a
  medicine.
- **Bioactivity** - binding affinity or inhibition against a target.

Two modeling families dominate. **Descriptor/fingerprint models** feed the
fixed vectors of the previous lesson into gradient boosting or a random
forest - fast, strong baselines. **Graph neural networks (GNNs)** operate
directly on the molecular graph, learning features by **message passing**:
each atom repeatedly aggregates information from its bonded neighbors, so
the network discovers the relevant substructures itself.

```python
import torch, torch.nn as nn
from torch_geometric.nn import GCNConv, global_mean_pool

class MolGNN(nn.Module):
    "Predict a molecular property from the atom-bond graph."
    def __init__(self, in_dim, hidden=64):
        super().__init__()
        self.c1 = GCNConv(in_dim, hidden)   # message passing layer 1
        self.c2 = GCNConv(hidden, hidden)   # message passing layer 2
        self.head = nn.Linear(hidden, 1)    # regress one property

    def forward(self, x, edge_index, batch):
        x = torch.relu(self.c1(x, edge_index))
        x = torch.relu(self.c2(x, edge_index))
        x = global_mean_pool(x, batch)      # graph-level readout
        return self.head(x)                 # e.g. predicted solubility
```

**Reaction prediction** turns ML toward synthesis. **Forward prediction**
asks "given these reactants and conditions, what product forms?"
**Retrosynthesis** runs it backward: "given a target molecule, what
reactions could make it?" Modern systems (for example transformer models
trained on reaction SMILES, as in IBM RXN) treat reactions like a
translation problem, and **synthesizability** scoring keeps generated
ideas realistic.

A recurring pitfall is **applicability domain**: a QSAR model is reliable
only for molecules resembling its training set. Predicting far outside
that chemical space is extrapolation, and honest pipelines flag it and
report **uncertainty**, not just a point estimate.

```mermaid
graph TD
    STRUCT["Molecular structure"] --> FEAT["Fingerprint or graph"]
    FEAT --> QSAR["QSAR property model"]
    FEAT --> GNN["Graph neural network"]
    QSAR --> PROP["Predicted property or ADMET"]
    GNN --> PROP
    STRUCT --> RXN["Reaction and retrosynthesis model"]
    RXN --> ROUTE["Predicted product or synthesis route"]
```

Remember: property and reaction models let you triage chemistry
computationally - but only within the applicability domain they were
trained on. Trust with uncertainty, then validate in the lab.
