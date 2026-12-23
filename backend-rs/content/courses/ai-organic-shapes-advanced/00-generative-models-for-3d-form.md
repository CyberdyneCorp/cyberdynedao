
# Generative models for 3D form

A **generative model** learns a distribution over shapes so it can synthesise new
ones. The main families applied to 3D:

```mermaid
flowchart TB
  GEN["Generative models for 3D"] --> VAE["VAE: encode -> latent -> decode"]
  GEN --> GAN["GAN: generator vs discriminator"]
  GEN --> AR["Autoregressive (voxel/mesh tokens)"]
  GEN --> DIFF["Diffusion (denoise from noise)"]
  VAE --> LAT["Sample latent z -> decode to SDF/voxel"]
  GAN --> LAT
```

A **variational autoencoder (VAE)** encodes a shape to a latent $\mathbf{z}$,
regularised toward a Gaussian, then decodes back; you generate by sampling
$\mathbf{z}\sim\mathcal{N}(0,I)$. Its loss balances reconstruction against a **KL**
term:

$$\mathcal{L} = \underbrace{\mathbb{E}\,\lVert \hat{x}-x\rVert^2}_{\text{reconstruction}} + \beta\,\underbrace{D_{KL}\!\big(q(z\mid x)\,\Vert\,p(z)\big)}_{\text{regularisation}}.$$

A **GAN** instead trains a generator against a discriminator (3D-GAN over voxels);
it produces sharp shapes but can suffer **mode collapse**. Operating on a *latent*
SDF (rather than raw voxels) keeps memory tractable.

```python
import torch, torch.nn.functional as F

def vae_loss(x_hat, x, mu, logvar, beta=1.0):
    recon = F.mse_loss(x_hat, x, reduction="sum")
    kld = -0.5 * torch.sum(1 + logvar - mu.pow(2) - logvar.exp())
    return recon + beta * kld

def sample_shape(decoder, latent_dim, n=1):
    z = torch.randn(n, latent_dim)        # sample prior -> new organic shape
    return decoder(z)                     # -> SDF / voxel grid
```

The **$\beta$** knob trades reconstruction fidelity against a smoother, more
disentangled latent space — too high and detail blurs, too low and sampling gives
artefacts:

```plot
{"title": "VAE trade-off: reconstruction error vs beta", "xLabel": "KL weight beta", "yLabel": "reconstruction error", "xRange": [0.1, 8], "yRange": [0, 6], "grid": true, "functions": [{"expr": "0.6*x+0.4", "label": "higher beta -> smoother latent, blurrier shapes", "color": "#dc2626"}]}
```

**Next:** diffusion models, today's strongest 3D generators.
