# PyTorch fundamentals

> These framework lessons are **read-along** — PyTorch isn't in the in-browser
> sandbox (it's a multi-GB GPU library). Run them in your own environment with
> `pip install torch`.

PyTorch feels like NumPy with two superpowers: tensors live on the **GPU**, and
every operation is recorded so gradients flow automatically (**autograd**).

```python
import torch

# A tensor that tracks gradients:
x = torch.tensor([2.0], requires_grad=True)
y = x ** 2 + 3 * x          # build a computation graph
y.backward()                # backprop
print(x.grad)               # dy/dx = 2x + 3 = 7.0
```

You define a model by subclassing `nn.Module` and writing `forward`:

```python
import torch.nn as nn

class MLP(nn.Module):
    def __init__(self):
        super().__init__()
        self.net = nn.Sequential(
            nn.Linear(4, 16), nn.ReLU(),
            nn.Linear(16, 3),          # 3-class logits
        )
    def forward(self, x):
        return self.net(x)
```

The pieces — `Linear`, `ReLU`, `Sequential`, autograd — compose into anything.
Next: the training loop that ties them together.
