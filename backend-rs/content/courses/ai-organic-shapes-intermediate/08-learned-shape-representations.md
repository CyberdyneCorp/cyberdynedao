
# Learned shape representations

To let AI *generate* shape, we need representations a neural network can produce.
The modern answer is **neural implicit fields**: a small MLP $f_\theta(\mathbf{p})$
that outputs an occupancy or signed distance at any point $\mathbf{p}$, optionally
conditioned on a **latent code** $\mathbf{z}$ describing the shape.

```mermaid
flowchart LR
  Z["Latent code z"] --> NET["MLP f_theta(p, z)"]
  P["Query point p"] --> NET
  NET --> SDF["Predicted SDF / occupancy"]
  SDF --> MC["Marching cubes -> mesh"]
  SHAPES["Dataset of shapes"] --> TRAIN["Train: fit SDF + learn latent space"]
  TRAIN --> Z
```

**DeepSDF** trains one network over a whole class of shapes, giving each a latent
$\mathbf{z}$; interpolating between two codes **morphs** smoothly between shapes —
the start of generative design. **Occupancy networks** predict inside/outside
instead of distance. The training loss is a clamped L1 on SDF samples:

$$\mathcal{L} = \sum_i \big| \,\text{clamp}(f_\theta(\mathbf{p}_i,\mathbf{z}),\delta) - \text{clamp}(s_i,\delta)\,\big| .$$

```python
import torch, torch.nn as nn

class DeepSDF(nn.Module):
    def __init__(self, latent=64, width=256):
        super().__init__()
        self.net = nn.Sequential(
            nn.Linear(latent + 3, width), nn.ReLU(),
            nn.Linear(width, width), nn.ReLU(),
            nn.Linear(width, 1), nn.Tanh(),         # signed distance (scaled)
        )

    def forward(self, z, p):                          # z:(B,latent) p:(B,3)
        return self.net(torch.cat([z, p], dim=-1)).squeeze(-1)
```

Such networks are **resolution-free** (query any point) and compact, and their
training loss falls steeply then plateaus as the latent space captures the shape
family:

```plot
{"title": "Neural-SDF reconstruction loss vs training epoch", "xLabel": "epoch (x10)", "yLabel": "reconstruction loss", "xRange": [0, 20], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.3*x)+0.05", "label": "loss decreases toward a floor", "color": "#16a34a"}]}
```

These latent shape spaces are exactly what generative and diffusion models sample
from — the subject of the Advanced course.

**Next:** quick knowledge check on quantitative organic-shape methods.
