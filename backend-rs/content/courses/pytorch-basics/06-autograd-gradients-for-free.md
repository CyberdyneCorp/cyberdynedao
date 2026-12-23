# Autograd — gradients for free

Training a model means adjusting weights to reduce a loss, and the
adjustment direction is the **gradient** - the derivative of the loss
with respect to each weight. Computing those derivatives by hand for
millions of weights is impossible; **autograd does it automatically**.

Mark a tensor with `requires_grad=True` and PyTorch records every
operation involving it into a graph. Call `.backward()` on the final
scalar and the graph is walked in reverse (backpropagation), filling
each tracked tensor's `.grad`:

```python
import torch

w = torch.tensor(2.0, requires_grad=True)
b = torch.tensor(1.0, requires_grad=True)
x = torch.tensor(3.0)

y = w * x + b        # y = 7.0; graph: y depends on w and b
loss = (y - 10.0) ** 2  # loss = 9.0

loss.backward()
print(w.grad)  # d loss / d w = 2 * (y - 10) * x = -18.0
print(b.grad)  # d loss / d b = 2 * (y - 10)     = -6.0
```

The gradient tells us: increasing `w` a little would *decrease* the loss
(negative gradient), so training will push `w` up. That is learning.

Three rules that prevent the classic bugs:

- **Gradients accumulate.** A second `backward()` *adds* to `.grad`,
  which is why every training step starts by zeroing gradients
  (`optimizer.zero_grad()`).
- **`backward()` needs a scalar** - you call it on the loss, a single
  number, not on a matrix.
- **Inference goes inside `torch.no_grad()`.** When you only want
  predictions, disabling recording saves memory and time:

```python
with torch.no_grad():
    prediction = w * x + b   # no graph is built here
```

```mermaid
graph LR
    W["Tensors with requires grad"] --> F["Forward pass computes loss"]
    F --> GR["Graph of operations recorded"]
    GR --> BW["backward walks graph in reverse"]
    BW --> G["grad filled for each weight"]
    G --> UP["Optimizer updates weights"]
```

Forward computes the loss, backward computes the blame - and .grad is
where the blame lands.
