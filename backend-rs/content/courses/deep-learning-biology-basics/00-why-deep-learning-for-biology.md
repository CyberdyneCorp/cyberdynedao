
# Why deep learning for biology

Biology became a data science. A single experiment can yield millions of
sequencing reads, thousands of single-cell expression profiles or terabytes of
microscopy. **Deep learning** — neural networks with many layers — excels when
the mapping from raw data to the answer is complex, non-linear and hard to
hand-code, which describes most biological problems.

Classical methods need humans to design features (e.g. GC content, motif
counts). Deep networks instead **learn representations** directly from data: a
model trained on millions of protein sequences discovers contacts and folds no
one programmed in.

```mermaid
flowchart LR
  RAW["Raw biology: sequences, images, expression"] --> NET["Deep network: learned features"]
  NET --> TASK["Task: classify, predict, generate"]
  TASK --> BIO["Biological insight"]
```

Landmark results — AlphaFold for protein structure, deep variant callers,
single-cell embeddings — share one ingredient: large labelled or self-supervised
datasets feeding flexible models. The trade-off is that networks are
data-hungry and can overfit, so understanding training is essential.

A recurring theme is the **dose-response sigmoid**, which also describes a
neuron's saturating output:

```plot
{"title": "Sigmoid response", "xLabel": "input", "yLabel": "output", "xRange": [0,10], "yRange": [0,1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "sigmoid", "color": "#2563eb"}]}
```

**Next:** the artificial neuron.
