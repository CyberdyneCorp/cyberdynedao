# End to end — a digit classifier

Every piece from the course, assembled: train the `DigitClassifier` on
MNIST (28x28 handwritten digits), evaluate it, save it, and use the GPU
when there is one.

```python
import torch
from torch import nn
from torch.utils.data import DataLoader
from torchvision import datasets, transforms

device = "cuda" if torch.cuda.is_available() else "cpu"

train_ds = datasets.MNIST("data", train=True, download=True,
                          transform=transforms.ToTensor())
test_ds = datasets.MNIST("data", train=False, download=True,
                         transform=transforms.ToTensor())
train_loader = DataLoader(train_ds, batch_size=64, shuffle=True)
test_loader = DataLoader(test_ds, batch_size=256)

model = nn.Sequential(               # same layers, compact form
    nn.Flatten(),
    nn.Linear(784, 128), nn.ReLU(),
    nn.Linear(128, 10),
).to(device)                         # move weights to the device

loss_fn = nn.CrossEntropyLoss()
optimizer = torch.optim.Adam(model.parameters(), lr=1e-3)

for epoch in range(3):
    model.train()
    for images, labels in train_loader:
        images, labels = images.to(device), labels.to(device)
        loss = loss_fn(model(images), labels)
        optimizer.zero_grad()
        loss.backward()
        optimizer.step()

    model.eval()
    correct = 0
    with torch.no_grad():
        for images, labels in test_loader:
            images, labels = images.to(device), labels.to(device)
            correct += (model(images).argmax(dim=1) == labels).sum().item()
    print(f"epoch {epoch}: accuracy {correct / len(test_ds):.3f}")
```

Three epochs reach roughly 97% accuracy on a laptop CPU in about a
minute - a genuinely working digit reader from ~30 lines.

The two remaining practical skills:

**The device dance.** `.to(device)` moves the model once and every
batch as it is used; model and data must live on the **same** device or
PyTorch raises the famous "expected all tensors on the same device"
error.

**Saving and loading** uses the `state_dict` - a dictionary of weight
tensors, independent of your code layout:

```python
torch.save(model.state_dict(), "digits.pt")     # save weights

model.load_state_dict(torch.load("digits.pt"))  # load into same shape
model.eval()                                     # ready for inference
```

Save the `state_dict`, not the model object - it survives refactors and
is the convention every tutorial and codebase expects.

```mermaid
graph TD
    DATA["MNIST via DataLoader"] --> TRAIN["Training loop 3 epochs"]
    MODEL["Sequential model on device"] --> TRAIN
    TRAIN --> EVAL["eval accuracy on test set"]
    EVAL --> SAVE["save state dict"]
    SAVE --> LOAD["load state dict later"]
    LOAD --> INF["Inference with no grad"]
```

Tensors, autograd, module, loss, optimizer, loop, data - one page of
code, and it is the same page at every scale.
