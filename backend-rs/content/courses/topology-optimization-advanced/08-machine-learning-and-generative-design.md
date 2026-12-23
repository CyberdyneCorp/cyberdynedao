
# Machine learning and generative design

The iterative cost of full topology optimization (dozens of FE solves) has driven a
wave of **machine-learning acceleration**. Three patterns dominate:

- **Surrogate / direct prediction**: a CNN or U-Net learns the map from boundary
  conditions and loads to the final density field, producing a near-optimal layout
  in one forward pass — then refined by a few real iterations.
- **Generative models** (GANs, VAEs, diffusion) explore *diverse* optimal-quality
  designs for the same problem, supporting human-in-the-loop "generative design"
  in CAD tools (Fusion 360, nTop, Ansys).
- **Online ML** inside the loop: predicting good initial densities or accelerating
  the linear solve.

A typical training target is the converged SIMP density; the loss combines pixel
error with a physics (compliance) penalty so predictions are not just visually but
*mechanically* plausible.

```python
import torch, torch.nn as nn

class TopoUNet(nn.Module):
    def __init__(self, in_ch=3):  # loads, BCs, volume-fraction channel
        super().__init__()
        self.enc = nn.Conv2d(in_ch, 32, 3, padding=1)
        self.dec = nn.Conv2d(32, 1, 3, padding=1)
    def forward(self, x):
        return torch.sigmoid(self.dec(torch.relu(self.enc(x))))  # density in [0,1]
```

```plot
{"title": "ML surrogate cuts iterations to convergence", "xLabel": "iteration", "yLabel": "compliance (normalised)", "xRange": [0, 12], "yRange": [0, 1], "grid": true, "functions": [{"expr": "0.15 + 0.85*exp(-0.4*x)", "label": "classic SIMP", "color": "#2563eb"}, {"expr": "0.15 + 0.4*exp(-0.9*x)", "label": "ML-initialised", "color": "#16a34a"}]}
```

```mermaid
flowchart LR
  BC["Loads + BCs + Vf"] --> NN["CNN / U-Net surrogate"]
  NN --> D0["Predicted density"]
  D0 --> FT["Few SIMP iterations (fine-tune)"]
  FT --> OUT["Optimal manufacturable design"]
```

**Next:** check your understanding of the state of the art.
