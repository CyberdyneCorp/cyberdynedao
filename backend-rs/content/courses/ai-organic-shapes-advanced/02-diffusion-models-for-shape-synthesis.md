
# Diffusion models for shape synthesis

**Diffusion models** are the state of the art for generative shape. They learn to
**reverse a noising process**: a forward chain gradually corrupts a shape (in
voxel, point-cloud or latent-SDF form) into Gaussian noise; a network learns to
**denoise** step by step, so sampling starts from pure noise and walks back to a
clean shape.

The forward step adds noise with a schedule $\beta_t$:

$$x_t = \sqrt{\bar{\alpha}_t}\,x_0 + \sqrt{1-\bar{\alpha}_t}\,\epsilon,\quad \bar{\alpha}_t=\prod_{s\le t}(1-\beta_s),$$

and the network $\epsilon_\theta(x_t,t)$ is trained to predict the noise, with loss
$\mathcal{L}=\mathbb{E}\,\lVert\epsilon-\epsilon_\theta(x_t,t)\rVert^2$. **Latent
diffusion** runs this inside a VAE's latent space (as in modern 3D systems and
Shap-E / point-cloud diffusion), and **conditioning** on a text or image embedding
gives prompt-driven generation.

```mermaid
flowchart LR
  X0["Clean shape x0"] --> FWD["Forward: add noise (beta_t schedule)"]
  FWD --> XT["Noisy x_T ~ N(0, I)"]
  XT --> REV["Reverse: denoise eps_theta(x_t, t)"]
  COND["Text / image condition"] --> REV
  REV --> GEN["Generated organic shape"]
```

```python
import torch

def ddpm_sample(model, shape, betas, cond=None):
    alphas = 1.0 - betas
    abar = torch.cumprod(alphas, dim=0)
    x = torch.randn(shape)                          # start from pure noise
    for t in reversed(range(len(betas))):
        eps = model(x, t, cond)                     # predicted noise
        a, ab = alphas[t], abar[t]
        mean = (x - betas[t] / torch.sqrt(1 - ab) * eps) / torch.sqrt(a)
        x = mean + (torch.sqrt(betas[t]) * torch.randn_like(x) if t > 0 else 0)
    return x                                        # -> latent / voxel shape
```

Sample quality (e.g. measured by a shape FID) **improves with the number of
denoising steps** but with diminishing returns, so practitioners trade steps for
speed:

```plot
{"title": "Generation quality vs denoising steps", "xLabel": "denoising steps (x100)", "yLabel": "sample quality (1 - normalized FID)", "xRange": [0, 10], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "1-exp(-0.5*x)", "label": "diminishing returns past ~few hundred steps", "color": "#16a34a"}]}
```

The output is rarely print-ready: it must be meshed, repaired and constrained —
the next lessons.

**Next:** topology optimisation and generative design.
