
# GANs for molecular generation

A **generative adversarial network (GAN)** pits a **generator** $G$ against a
**discriminator** $D$ in a minimax game:

$$\min_G \max_D \; \mathbb{E}_{x\sim p_{data}}[\log D(x)] + \mathbb{E}_{z\sim p_z}[\log(1 - D(G(z)))].$$

$D$ learns to tell real molecules from fakes; $G$ learns to fool $D$. At the
ideal equilibrium $G$ reproduces the data distribution. GANs give **no explicit
likelihood**, which is why validity/novelty metrics matter so much here.

For molecules, **ORGAN/MolGAN** combine the adversarial loss with a **reward**
(a property score) — often via reinforcement learning because discrete
SMILES/graph outputs are not directly differentiable through sampling.
**MolGAN** generates graphs directly and is fast (one shot) but prone to
**mode collapse** (low uniqueness).

```mermaid
flowchart LR
  Z["Noise z"] --> G["Generator"]
  G --> FAKE["Fake molecule"]
  DATA["Real molecules"] --> D["Discriminator"]
  FAKE --> D
  D --> LOSS["Real vs fake signal"]
  LOSS -->|update| G
  LOSS -->|update| D
```

Training is delicate: if $D$ wins too fast, gradients to $G$ vanish.
**Wasserstein GANs (WGAN-GP)** replace the loss with an Earth-Mover distance and
a gradient penalty to stabilize this. A healthy run keeps generator and
discriminator losses in a balanced, oscillating regime rather than one
collapsing.

```plot
{"title": "Generator loss in an unstable vs stable GAN", "xLabel": "training steps", "yLabel": "generator loss", "xRange": [0, 10], "yRange": [0, 6], "grid": true, "functions": [{"expr": "2 + sin(2*x)", "label": "stable (balanced)", "color": "#16a34a"}, {"expr": "5*exp(-0.5*x)", "label": "vanishing gradient", "color": "#dc2626"}]}
```

**Next:** building molecules as graphs.
