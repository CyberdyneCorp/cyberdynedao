
# Graph-based molecular generation

Strings can produce chemically odd intermediates; **graph generation** works on
the molecule's native structure, guaranteeing valences are respected at each
step. A molecule is a graph $G=(V,E)$ with atom features on nodes and bond types
on edges, processed by **message-passing GNNs** that update each atom from its
neighbors.

Two generation strategies dominate:

- **Autoregressive graph models** (e.g. **GraphAF**, **MolecularRNN**) add atoms
  and bonds one at a time, applying valence masks so every partial graph stays
  valid.
- **One-shot models** (e.g. **MolGAN**, graph VAEs) emit the whole
  adjacency/feature tensor at once — fast, but must reconcile a permutation
  problem and often score lower on validity.

```mermaid
flowchart LR
  START["Empty / seed graph"] --> ADDA["Add atom"]
  ADDA --> ADDB["Add bond (valence-masked)"]
  ADDB --> STOP{"Terminate?"}
  STOP -->|no| ADDA
  STOP -->|yes| MOL["Final molecular graph"]
```

A key advantage: enforcing valence rules at each step lets autoregressive graph
models reach near-100% validity without a post-hoc filter, whereas raw SMILES
models lose many samples to parse errors. The trade-off is more steps per
molecule and a more complex decoder.

```plot
{"title": "Validity vs valence masking strength", "xLabel": "constraint strictness", "yLabel": "fraction valid", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-3)))", "label": "valid fraction", "color": "#2563eb"}]}
```

**Next:** steering generators with reinforcement learning.
