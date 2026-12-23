
# Layers, depth and forward propagation

A **layer** is a set of neurons sharing the same inputs. Stack layers and the
output of one becomes the input of the next — a **multilayer perceptron**
(MLP). Computing the output for an input is **forward propagation**: each layer
applies a matrix multiply plus bias, then an activation.

$$h^{(1)}=\sigma(W^{(1)}x+b^{(1)}), \quad h^{(2)}=\sigma(W^{(2)}h^{(1)}+b^{(2)})$$

```mermaid
flowchart LR
  IN["Input layer"] --> H1["Hidden layer 1"]
  H1 --> H2["Hidden layer 2"]
  H2 --> OUT["Output layer"]
```

**Depth** (number of layers) lets the network build features hierarchically:
early layers detect simple patterns (a single nucleotide motif), later layers
combine them (a regulatory element). For a gene-expression classifier, the
input might be 20000 gene values and the output a tissue-type probability.

The modern default activation is **ReLU**, $\max(0,z)$, which is cheap and
avoids the vanishing gradients that plague saturating sigmoids in deep stacks.
Its positive branch grows linearly:

```plot
{"title": "ReLU activation", "xLabel": "z", "yLabel": "output", "xRange": [-4,4], "yRange": [0,4], "grid": true, "functions": [{"expr": "(abs(x)+x)/2", "label": "ReLU(z)", "color": "#16a34a"}]}
```

**Next:** measuring error with a loss function.
