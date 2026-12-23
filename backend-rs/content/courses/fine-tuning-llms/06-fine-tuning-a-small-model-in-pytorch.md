# Fine-tuning a small model in PyTorch

Fine-tuning is **transfer learning**: take a network already trained on a large
dataset, keep most of what it learned, and adapt it to a new task with a small
dataset. The classic recipe:

1. **Load** a pretrained model.
2. **Freeze** the early layers (the general feature extractor) by setting `requires_grad = False`.
3. **Replace the head** with a new output layer for your task.
4. **Train** only the new head (and optionally unfreeze the top layers later with a small learning rate).

```python
import torch
from torchvision import models

model = models.resnet18(weights="IMAGENET1K_V1")

for param in model.parameters():      # 1-2. freeze the backbone
    param.requires_grad = False

model.fc = torch.nn.Linear(model.fc.in_features, 3)   # 3. new 3-class head

optimizer = torch.optim.Adam(
    model.fc.parameters(), lr=1e-3    # 4. train only the head
)
```

Two ideas carry straight over to LLMs. **Freezing** means you update only a
small part of the network, which is faster and needs far less memory.
**Learning rate discipline** - fine-tuning uses a **much smaller** learning
rate than training from scratch, because you only want to nudge good weights,
not overwrite them.

```mermaid
graph LR
    A["Pretrained model"] --> B["Freeze backbone"]
    B --> C["Replace head"]
    C --> D["Train head on small data"]
    D --> E["Optional unfreeze top with tiny LR"]
```

If you understand this small-model example, LoRA on an LLM will feel familiar:
it is the same instinct - update a tiny slice of the network instead of all of
it.
