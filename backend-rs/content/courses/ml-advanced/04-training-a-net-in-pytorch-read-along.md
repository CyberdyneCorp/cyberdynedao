# Training a net in PyTorch

The canonical loop is five lines you'll write a thousand times: **forward →
loss → zero grads → backward → step.**

```python
import torch
import torch.nn as nn

model = MLP()
optimizer = torch.optim.Adam(model.parameters(), lr=1e-3)
loss_fn = nn.CrossEntropyLoss()          # softmax + cross-entropy in one

for epoch in range(100):
    for xb, yb in train_loader:          # mini-batches
        optimizer.zero_grad()            # clear last step's gradients
        logits = model(xb)               # forward
        loss = loss_fn(logits, yb)       # compare to labels
        loss.backward()                  # autograd computes all gradients
        optimizer.step()                 # update every parameter

# Evaluation: no gradients, model in eval mode
model.eval()
with torch.no_grad():
    preds = model(x_test).argmax(dim=1)
    acc = (preds == y_test).float().mean()
    print("test accuracy:", acc.item())
```

`zero_grad` matters: PyTorch **accumulates** gradients, so you must clear them
each step. `CrossEntropyLoss` expects raw logits (it applies softmax
internally). `no_grad` + `eval()` switch off gradient tracking and dropout for
inference. That's the whole game — every PyTorch project is a variation on this
loop.
