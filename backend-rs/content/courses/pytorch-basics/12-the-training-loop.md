# The training loop

Everything so far meets in five lines that you will write for the rest
of your PyTorch life. This is the heart of the framework - there is no
hidden `fit()` doing magic; you write the loop:

```python
import torch
from torch import nn

# tiny regression: learn y = 2x + 1 from noisy points
x = torch.linspace(-1, 1, 100).reshape(-1, 1)
y = 2 * x + 1 + 0.1 * torch.randn_like(x)

model = nn.Linear(1, 1)
loss_fn = nn.MSELoss()
optimizer = torch.optim.SGD(model.parameters(), lr=0.1)

for epoch in range(200):
    pred = model(x)              # 1. forward: predictions
    loss = loss_fn(pred, y)      # 2. loss: how wrong

    optimizer.zero_grad()        # 3. reset old gradients
    loss.backward()              # 4. backward: compute gradients
    optimizer.step()             # 5. update the weights

print(model.weight.item(), model.bias.item())  # close to 2.0 and 1.0
```

Run it: the printed weight and bias converge to the true 2 and 1. A
model just *learned* from data, and you can see every moving part.

The vocabulary around the loop:

- An **epoch** is one full pass over the training data.
- **`model.train()` / `model.eval()`** switch layer behavior (dropout,
  batch norm). Habit: `train()` before the loop, `eval()` before
  evaluation - even when the model has neither layer type yet.
- **Evaluation** wraps in `no_grad` and measures what you care about:

```python
model.eval()
with torch.no_grad():
    test_pred = model(x_test)
    accuracy = (test_pred.argmax(dim=1) == y_test).float().mean()
```

- **`loss.item()`** extracts the Python number for logging. Watch it
  fall epoch by epoch; if it does not, revisit the learning rate.

```mermaid
graph LR
    FW["1 forward pred"] --> LS["2 loss"]
    LS --> ZG["3 zero grad"]
    ZG --> BW["4 backward"]
    BW --> ST["5 step"]
    ST --> FW
    ST --> EV["eval with no grad each epoch"]
```

Forward, loss, zero, backward, step - say it like a mantra; every
PyTorch project from here to GPT is this loop with bigger pieces.
