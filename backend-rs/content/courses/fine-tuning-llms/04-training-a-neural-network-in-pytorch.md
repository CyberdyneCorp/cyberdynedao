# Training a neural network in PyTorch

Before fine-tuning an LLM, you need the mechanics of training any network in
PyTorch. Four pieces do all the work:

- **Tensors** - n-dimensional arrays that live on CPU or GPU.
- **Autograd** - PyTorch records operations and computes gradients automatically with `.backward()`.
- **Module** - `nn.Module` holds the layers and their learnable parameters.
- **Optimizer** - updates the parameters using the gradients (for example `Adam`).

The **training loop** is always the same shape: forward pass, compute loss,
zero the old gradients, backward pass, optimizer step.

```python
import torch
from torch import nn

model = nn.Sequential(nn.Linear(784, 128), nn.ReLU(), nn.Linear(128, 10))
loss_fn = nn.CrossEntropyLoss()
optimizer = torch.optim.Adam(model.parameters(), lr=1e-3)

for images, labels in train_loader:
    logits = model(images)            # forward pass
    loss = loss_fn(logits, labels)    # how wrong we are
    optimizer.zero_grad()             # clear old gradients
    loss.backward()                   # autograd computes gradients
    optimizer.step()                  # update the weights
```

The **loss** measures error; **gradients** point in the direction that reduces
it; the **learning rate** controls how big a step you take. Training is just
this loop repeated over many **epochs** until the loss stops improving.

```mermaid
graph LR
    A["Forward pass"] --> B["Compute loss"]
    B --> C["zero grad"]
    C --> D["loss backward"]
    D --> E["optimizer step"]
    E --> A
```

Every fine-tuning method in this course is a variation on this exact loop - what
changes is which parameters you update and how you feed in the data.
