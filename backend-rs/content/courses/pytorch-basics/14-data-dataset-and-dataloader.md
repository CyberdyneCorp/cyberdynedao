# Data — Dataset and DataLoader

Real datasets do not fit in one tensor on the GPU. PyTorch splits the
problem in two: a **`Dataset`** knows how to get *one* example, and a
**`DataLoader`** turns any dataset into shuffled **mini-batches**.

A custom dataset is a class with two methods:

```python
from torch.utils.data import Dataset, DataLoader

class PointsDataset(Dataset):
    def __init__(self, x, y):
        self.x, self.y = x, y

    def __len__(self):
        return len(self.x)          # how many examples

    def __getitem__(self, i):
        return self.x[i], self.y[i] # example number i

dataset = PointsDataset(x, y)
loader = DataLoader(dataset, batch_size=32, shuffle=True)

for batch_x, batch_y in loader:     # ready-made mini-batches
    ...
```

Why mini-batches instead of the whole dataset at once?

- **Memory** - a million images do not fit on any GPU at once.
- **Better training** - the slight noise of small batches actually
  helps models generalize; batch sizes of 32-256 are the norm.
- **`shuffle=True`** re-orders examples every epoch so the model never
  learns the accidental order of the file.

For the classics, `torchvision` ships datasets and the tensor
conversion in two lines:

```python
from torchvision import datasets, transforms

train_ds = datasets.MNIST(
    "data", train=True, download=True, transform=transforms.ToTensor()
)
train_loader = DataLoader(train_ds, batch_size=64, shuffle=True)
```

`transform` runs on every example as it is loaded - `ToTensor()`
converts images to `[0, 1]` float tensors; augmentations (random crops,
flips) plug in the same way.

```mermaid
graph LR
    DS["Dataset len and getitem"] --> DL["DataLoader"]
    DL --> SH["Shuffle every epoch"]
    DL --> BT["Mini-batches of 32-256"]
    TF["Transform per example"] --> DS
    BT --> LOOP["Training loop consumes batches"]
```

Dataset answers "give me example i"; DataLoader answers "give me the
next shuffled batch" - and the training loop never worries about either.
