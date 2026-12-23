
# Backpropagation and overfitting

**Backpropagation** computes every weight's gradient efficiently using the
chain rule, propagating the error from the output back through each layer. It
reuses intermediate results from the forward pass, so the cost is comparable to
one forward pass rather than separately perturbing each weight.

```mermaid
flowchart LR
  FWD["Forward pass: compute output & loss"] --> BWD["Backward pass: chain-rule gradients"]
  BWD --> UPD["Update all weights"]
```

A trained network must **generalise** to new data, not memorise the training
set. **Overfitting** — low training loss but high validation loss — is the
central danger, especially with the small, noisy datasets common in biology.

Defences include holding out a **validation set**, **early stopping**,
**dropout** (randomly zeroing units during training), **weight decay** (L2
regularisation) and data augmentation. The hallmark of overfitting is the gap
that opens between training and validation error as training continues:

```plot
{"title": "Overfitting: validation error rebounds", "xLabel": "training epoch", "yLabel": "validation error", "xRange": [0,10], "yRange": [0,2], "grid": true, "functions": [{"expr": "exp(-0.5*x) + 0.05*x^2", "label": "val error", "color": "#dc2626"}]}
```

Watch this curve: the minimum marks where to stop. Together, backpropagation
plus regularisation are the foundation every architecture in the next courses
builds on.

**Next:** convolutional networks for sequence and image data.
