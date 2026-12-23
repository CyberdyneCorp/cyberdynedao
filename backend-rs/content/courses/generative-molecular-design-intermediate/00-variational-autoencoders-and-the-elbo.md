
# Variational autoencoders and the ELBO

A **variational autoencoder (VAE)** learns an **encoder** $q_\phi(z \mid x)$ that
maps a molecule to a distribution over a latent vector $z$, and a **decoder**
$p_\theta(x \mid z)$ that reconstructs molecules from $z$. Because the true
likelihood is intractable, we maximize the **evidence lower bound (ELBO)**:

$$\mathcal{L}_{ELBO} = \mathbb{E}_{q_\phi(z|x)}[\log p_\theta(x|z)] - D_{KL}\!\big(q_\phi(z|x)\,\|\,p(z)\big).$$

The first term is **reconstruction**; the second is a **KL regularizer**
pulling the posterior toward a prior $p(z)=\mathcal{N}(0,I)$. The
**reparameterization trick**, $z = \mu + \sigma \odot \epsilon$ with
$\epsilon \sim \mathcal{N}(0,I)$, makes sampling differentiable.

The payoff for chemistry is a **smooth, continuous latent space**: nearby points
decode to similar molecules, so we can interpolate and run gradient-based
property optimization (as in the ChemVAE / JT-VAE line of work).

```mermaid
flowchart LR
  X["Molecule x"] --> ENC["Encoder q(z|x)"]
  ENC --> Z["Latent z ~ N(mu, sigma)"]
  Z --> DEC["Decoder p(x|z)"]
  DEC --> XR["Reconstruction x'"]
  PRIOR["Prior N(0, I)"] -.KL.-> ENC
```

Tuning the KL weight $\beta$ (the **beta-VAE** idea) trades reconstruction for a
more disentangled, well-behaved latent space — too much KL and the decoder
ignores $z$ (**posterior collapse**).

```plot
{"title": "Reconstruction error vs KL weight beta", "xLabel": "KL weight beta", "yLabel": "reconstruction error", "xRange": [0, 10], "yRange": [0, 6], "grid": true, "functions": [{"expr": "0.5 + 0.5*exp(0.4*x)", "label": "recon error", "color": "#dc2626"}]}
```

**Next:** generating with adversaries — GANs for molecules.
