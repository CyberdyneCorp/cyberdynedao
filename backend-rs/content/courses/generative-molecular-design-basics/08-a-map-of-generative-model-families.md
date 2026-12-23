
# A map of generative model families

Several model families learn $p(x)$ in different ways; each trades off sample
quality, diversity, training stability and likelihood access.

- **Autoregressive models** (RNNs, Transformers over SMILES/SELFIES): generate
  token by token; stable, exact likelihood, but sequential.
- **Variational autoencoders (VAEs)**: encode molecules into a smooth
  **latent space** you can optimize in; enable interpolation.
- **Generative adversarial networks (GANs)**: a generator vs a discriminator;
  sharp samples but no likelihood and tricky training.
- **Normalizing flows**: invertible maps giving *exact* likelihood.
- **Diffusion / score-based models**: iteratively denoise; current
  state-of-the-art for 3D structures.
- **Reinforcement learning**: not a density model but a way to *steer* any
  generator toward a reward.

```mermaid
flowchart TB
  GEN["Generative models for molecules"] --> AR["Autoregressive (SMILES)"]
  GEN --> VAE["VAE: latent space"]
  GEN --> GAN["GAN: adversarial"]
  GEN --> FLOW["Normalizing flows"]
  GEN --> DIFF["Diffusion / score-based"]
  GEN --> RL["Reinforcement learning (steering)"]
```

There is a rough trade-off: methods with sharper, more diverse samples often
sacrifice tractable likelihood, while likelihood-based methods can be blurrier
or slower. No single model wins on every axis.

```plot
{"title": "Sample quality vs likelihood tractability (illustrative)", "xLabel": "sample sharpness", "yLabel": "likelihood tractability", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "9/(x+1)", "label": "trade-off frontier", "color": "#16a34a"}]}
```

**Next:** test your grasp of the fundamentals.
