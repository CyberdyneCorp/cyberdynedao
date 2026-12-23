# Building models with nn.Module

A model is a function with learnable weights. In PyTorch you write it as
a class inheriting **`nn.Module`**: layers are declared in `__init__`,
and **`forward`** says how data flows through them.

```python
import torch
from torch import nn

class DigitClassifier(nn.Module):
    def __init__(self):
        super().__init__()
        self.flatten = nn.Flatten()          # 28x28 image -> 784 vector
        self.hidden = nn.Linear(784, 128)    # 784 inputs -> 128 outputs
        self.act = nn.ReLU()                 # nonlinearity
        self.out = nn.Linear(128, 10)        # 10 classes: digits 0-9

    def forward(self, x):
        x = self.flatten(x)
        x = self.act(self.hidden(x))
        return self.out(x)                   # raw scores called logits

model = DigitClassifier()
batch = torch.randn(32, 1, 28, 28)           # 32 fake grayscale images
logits = model(batch)                        # shape [32, 10]
```

What each piece is:

- **`nn.Linear(in, out)`** - a fully connected layer: `y = x @ W.T + b`,
  with `W` and `b` created for you, `requires_grad` already set.
- **`nn.ReLU()`** - the nonlinearity between layers. Without it,
  stacked linear layers collapse into one linear layer; nonlinearity is
  what lets networks learn curves, not just lines.
- **`model(batch)` calls `forward`** - you never call `forward`
  directly; calling the module also runs PyTorch's hooks.
- **`model.parameters()`** yields every weight in every registered
  layer - exactly what you will hand to the optimizer.

The first dimension is always the **batch**: shape `[32, 1, 28, 28]`
means 32 images processed together, and every layer preserves that
convention.

```mermaid
graph LR
    IN["Batch 32x1x28x28"] --> FL["Flatten to 32x784"]
    FL --> L1["Linear 784 to 128"]
    L1 --> RE["ReLU"]
    RE --> L2["Linear 128 to 10"]
    L2 --> LG["Logits 32x10"]
```

Declare layers in __init__, wire them in forward, call the model like a
function - that is every PyTorch model, from this one to a transformer.
