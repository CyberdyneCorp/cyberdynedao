
# The attention mechanism

**Attention** lets a model weigh all positions of a sequence directly, rather
than passing information step by step. Each position emits a **query**, **key**
and **value**; the output at a position is a weighted average of all values,
where the weights come from how well its query matches each key.

$$\text{Attention}(Q,K,V)=\text{softmax}\!\left(\frac{QK^{\top}}{\sqrt{d_k}}\right)V$$

The $\sqrt{d_k}$ scaling keeps the dot products from growing too large and
saturating the softmax. Attention solves the long-range problem cheaply in
sequence length per layer: any two residues can interact in a single step.

```mermaid
flowchart LR
  Q["Query"] --> SCORE["Q . K scores"]
  K["Keys"] --> SCORE
  SCORE --> SM["softmax weights"]
  V["Values"] --> OUT["weighted sum"]
  SM --> OUT
```

In proteins, attention maps often align with **residue contacts** in the folded
structure — the model learns which positions co-vary. The softmax that produces
attention weights sharpens differences between scores:

```plot
{"title": "Softmax weight vs relative score", "xLabel": "score gap", "yLabel": "attention weight", "xRange": [0,10], "yRange": [0,1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "weight", "color": "#2563eb"}]}
```

**Next:** assembling attention into the transformer.
