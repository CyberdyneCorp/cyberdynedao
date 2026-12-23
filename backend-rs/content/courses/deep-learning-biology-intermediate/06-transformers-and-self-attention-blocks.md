
# Transformers and self-attention blocks

The **transformer** stacks blocks of **multi-head self-attention** and
position-wise feed-forward layers, glued by residual connections and layer
normalisation. Multiple heads let the model attend to different relationships
simultaneously (e.g. one head tracks secondary structure, another tracks
hydrophobic contacts).

```mermaid
flowchart TB
  IN["Token + positional embeddings"] --> MHA["Multi-head self-attention"]
  MHA --> ADD1["Add & norm"]
  ADD1 --> FF["Feed-forward"]
  FF --> ADD2["Add & norm"]
  ADD2 --> OUT["Block output (repeat N times)"]
```

Because attention is order-agnostic, transformers add **positional encodings**
so the model knows residue order. Residual connections let gradients flow
through deep stacks, enabling models with dozens of layers and billions of
parameters.

Transformers underpin modern biology: protein language models (ESM, ProtTrans),
nucleotide models (DNABERT, the Nucleotide Transformer) and the Evoformer in
AlphaFold2. Their compute per layer scales with the **square** of sequence
length, which motivates efficient-attention variants for long genomes:

```plot
{"title": "Self-attention cost vs sequence length", "xLabel": "sequence length", "yLabel": "relative compute", "xRange": [0,10], "yRange": [0,100], "grid": true, "functions": [{"expr": "x^2", "label": "O(L^2)", "color": "#dc2626"}]}
```

**Next:** turning biological tokens into embeddings.
