# CNNs for scene classification

**Scene classification** assigns **one label to a whole tile**: this patch
is "forest", "residential", "water", or "cropland". It is the simplest
GeoAI task and a good place to understand how a **CNN** turns pixels into
a decision.

A CNN stacks three ideas:

- **Convolution** - slide a small learnable filter over the image; it
  responds to a local pattern (an edge, a texture) wherever it appears.
  Sharing the filter across the image is what makes it efficient and
  translation-tolerant.
- **Pooling / stride** - downsample so deeper layers see a larger area
  (the **receptive field** grows) while the map shrinks.
- **Nonlinearity** - a ReLU after each convolution lets the network learn
  patterns that are not just linear mixes of bands.

The output of a convolution at one location is a weighted sum over a
window plus a bias, then a nonlinearity:

```text
out(i,j) = ReLU( sum over window of  W * input  +  b )
```

Rather than train from scratch, you almost always start from a
**pretrained backbone** (ResNet, EfficientNet) and **fine-tune** it. The
one twist for geospatial: adapt the first layer to your band count, and if
you have few labels, use **transfer learning** so the network reuses
generic edge and texture filters:

```python
import torch.nn as nn
from torchvision.models import resnet18

model = resnet18(weights="IMAGENET1K_V1")
# adapt the stem to 13 Sentinel-2 bands instead of 3 (RGB)
model.conv1 = nn.Conv2d(13, 64, kernel_size=7, stride=2, padding=3, bias=False)
# swap the head for our number of land-cover classes
model.fc = nn.Linear(model.fc.in_features, 10)
```

```mermaid
graph LR
    TILE["Input tile bands by H by W"] --> C1["Conv and ReLU edges"]
    C1 --> P1["Pool downsample"]
    P1 --> C2["Conv and ReLU textures"]
    C2 --> P2["Pool downsample"]
    P2 --> GAP["Global average pool"]
    GAP --> FC["Fully connected head"]
    FC --> LABEL["One class per tile"]
```

Datasets like **EuroSAT** (Sentinel-2 land-use patches) and **UC Merced**
are the classic benchmarks here. Remember: classification gives one label
per tile; a pretrained backbone with an adapted stem and head gets you
strong results from modest labelled data.
