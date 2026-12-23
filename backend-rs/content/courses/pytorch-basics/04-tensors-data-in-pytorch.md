# Tensors — data in PyTorch

Everything in PyTorch is a **tensor**: the inputs, the model's weights,
the predictions, the loss. Getting comfortable with creating and
reshaping them is half the battle.

**Creating tensors:**

```python
import torch

a = torch.tensor([[1.0, 2.0], [3.0, 4.0]])  # from data
z = torch.zeros(3, 4)                        # 3x4 of zeros
r = torch.randn(2, 3)                        # random normal values
s = torch.arange(6)                          # tensor([0, 1, 2, 3, 4, 5])
```

Every tensor has three attributes you will check constantly:

```python
a.shape   # torch.Size([2, 2])  - the dimensions
a.dtype   # torch.float32       - the number type
a.device  # cpu (or cuda:0)     - where it lives
```

**Shape is everything.** Most PyTorch bugs are shape bugs, and
`.reshape` / `.view` are the daily tools:

```python
x = torch.arange(12)        # shape [12]
m = x.reshape(3, 4)         # shape [3, 4]
f = m.reshape(-1)           # back to [12]; -1 means "figure it out"
b = m.unsqueeze(0)          # shape [1, 3, 4] - add a batch dimension
```

**Operations** are elementwise by default, `@` is matrix multiplication,
and **broadcasting** stretches compatible shapes automatically:

```python
u = torch.tensor([[1.0], [2.0], [3.0]])  # shape [3, 1]
v = torch.tensor([10.0, 20.0])           # shape [2]
print(u + v)                              # shape [3, 2] - broadcast
w = torch.randn(4, 3) @ torch.randn(3, 2) # shape [4, 2]
```

Reductions collapse dimensions: `t.sum()`, `t.mean(dim=0)`,
`t.argmax(dim=1)` - the `dim` argument says which axis disappears.

```mermaid
graph LR
    C["Create tensor zeros randn arange"] --> AT["shape dtype device"]
    AT --> R["reshape view unsqueeze"]
    R --> O["Elementwise ops and matmul"]
    O --> B["Broadcasting aligns shapes"]
    O --> RD["Reductions sum mean argmax"]
```

When something breaks, print `.shape` first - it is the answer more
often than not.
