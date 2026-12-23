
# Deep generative models of geometry

Classical generative design *optimizes* geometry; **deep generative models**
*learn a distribution* over geometry and sample new shapes from it. Trained on a
corpus of designs, a model maps a low-dimensional **latent vector** $\mathbf{z}$
to a full shape, so navigating $\mathbf{z}$ explores a smooth space of plausible
parts.

Three families dominate:

- **Variational autoencoders (VAEs)** — encode a shape to a latent $\mathbf{z}$
  and decode it back, maximizing the evidence lower bound
  $$\mathcal{L} = \mathbb{E}_{q(z|x)}[\log p(x|z)] - D_{\mathrm{KL}}(q(z|x)\,\|\,p(z)).$$
- **Generative adversarial networks (GANs)** — a generator vs a discriminator,
  producing sharp shapes but trickier to train.
- **Diffusion models** — learn to denoise; current state of the art for fidelity
  and diversity, the basis of text-to-3D.

Representations vary: voxels, point clouds, signed distance fields (SDF), meshes,
or B-rep command sequences. As the latent dimension grows, reconstruction error
falls but the space gets harder to search — a capacity/usability trade-off:

```plot
{"title": "Reconstruction error vs latent dimension", "xLabel": "latent dimension", "yLabel": "reconstruction error (relative)", "xRange": [2, 64], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1.5/sqrt(x)", "label": "error decreases with capacity", "color": "#16a34a"}]}
```

```python
import numpy as np

# Interpolate in latent space between two designs (linear walk)
rng = np.random.default_rng(0)
z_a = rng.standard_normal(8)        # latent code of design A
z_b = rng.standard_normal(8)        # latent code of design B

def lerp(a, b, t):
    return (1 - t) * a + t * b       # decode(lerp) yields a smooth morph A->B

for t in [0.0, 0.5, 1.0]:
    z = lerp(z_a, z_b, t)
    print("t =", t, "||z|| =", round(np.linalg.norm(z), 3))
```

```mermaid
flowchart LR
  DATA["Corpus of designs"] --> ENC["Encoder"]
  ENC --> Z["Latent space z"]
  Z --> DEC["Decoder / generator"]
  DEC --> SHAPE["New geometry"]
  COND["Condition - text, constraints"] -.->|"steer"| DEC
```

**Next:** neural networks that replace the physics solver.
