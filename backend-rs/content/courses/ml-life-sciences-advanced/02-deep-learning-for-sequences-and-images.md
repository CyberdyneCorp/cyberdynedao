
# Deep learning for sequences and images

When features are hard to hand-craft, **deep neural networks** learn them.
**Convolutional neural networks (CNNs)** excel on regular grids — histopathology
slides, microscopy, and DNA read as a 1D sequence (DeepBind, Basset predict
transcription-factor binding). **Recurrent networks and transformers** model
order in sequences; **transformers** with self-attention now dominate protein and
genomic modelling (Enformer for regulatory activity).

```mermaid
flowchart LR
  INPUT["Sequence / image"] --> LAYERS["Stacked layers learn features"]
  LAYERS --> REP["Learned representation"]
  REP --> HEAD["Task head"]
  HEAD --> OUT["Prediction"]
  OUT --> BP["Backprop updates weights"]
  BP --> LAYERS
```

Training minimises a loss by **stochastic gradient descent** with
backpropagation. Deep models are data-hungry and prone to overfitting, mitigated
by **dropout**, **batch normalisation**, weight decay and **data augmentation**
(rotations/flips for images). Validation loss typically falls then rises as the
network starts memorising — **early stopping** halts at the minimum:

```plot
{"title": "Validation loss vs training epochs (early stopping)", "xLabel": "training epoch", "yLabel": "validation loss", "xRange": [0, 20], "yRange": [0, 2], "grid": true, "functions": [{"expr": "0.3 + 0.05*(x-8)^2/3", "label": "stop at the minimum", "color": "#2563eb"}]}
```

**Next:** reusing pretrained knowledge with transfer learning.
