# Losses and optimizers

Training needs two more pieces: a **loss function** that scores how
wrong the model is (one number - lower is better), and an **optimizer**
that uses gradients to nudge every weight in the direction that lowers
that number.

**Choosing the loss** follows the task:

```python
from torch import nn

loss_fn = nn.MSELoss()            # regression: predict a number
loss_fn = nn.CrossEntropyLoss()   # classification: pick a class
```

`CrossEntropyLoss` takes the model's raw **logits** (shape
`[batch, classes]`) and the true class indices (shape `[batch]`) - no
softmax layer needed; it is built in:

```python
import torch

logits = torch.tensor([[2.0, 0.5, 0.1], [0.2, 3.0, 0.3]])
targets = torch.tensor([0, 1])        # true classes
loss = nn.CrossEntropyLoss()(logits, targets)   # small: both correct
```

**The optimizer** implements gradient descent: after `backward()` fills
`.grad`, `optimizer.step()` moves each weight a little against its
gradient. The step size is the **learning rate** - the most important
hyperparameter in deep learning:

```python
optimizer = torch.optim.SGD(model.parameters(), lr=0.01)   # the classic
optimizer = torch.optim.Adam(model.parameters(), lr=1e-3)  # the default choice
```

- **SGD**: weight = weight - lr * grad. Simple, well understood.
- **Adam**: adapts the step per weight using running averages of
  gradients - usually converges faster with less tuning, which is why
  `Adam` with `lr=1e-3` is the standard starting point.

Too high a learning rate and the loss explodes or oscillates; too low
and training crawls. When in doubt, start at `1e-3` and adjust by
factors of 10.

```mermaid
graph LR
    P["Predictions logits"] --> L["Loss one number"]
    T["Targets"] --> L
    L --> B["backward fills grads"]
    B --> O["Optimizer step updates weights"]
    O --> P
```

Loss says how wrong; gradients say which way; the optimizer says how
far - repeated until the loss stops falling.
