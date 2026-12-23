
# Denoising diffusion and score-based models

**Diffusion models** are the current frontier for molecular generation. A
**forward process** gradually adds Gaussian noise to data over $T$ steps until
it becomes pure noise; a neural network learns the **reverse process** that
denoises step by step, turning noise into molecules.

The forward step is
$x_t = \sqrt{\alpha_t}\,x_{t-1} + \sqrt{1-\alpha_t}\,\epsilon$, and the network
$\epsilon_\theta(x_t, t)$ is trained to predict the added noise with the simple
objective

$$\mathcal{L} = \mathbb{E}_{t,x_0,\epsilon}\big[\|\epsilon - \epsilon_\theta(x_t,t)\|^2\big].$$

This is equivalent to **score matching**: learning $\nabla_x \log p(x)$, the
direction toward higher data density. Diffusion sidesteps GAN instability and
VAE blur, giving high-quality, diverse samples.

```mermaid
flowchart LR
  X0["Molecule x0"] -->|add noise| XT["Noisy x_T (~ pure noise)"]
  XT -->|learned denoiser eps_theta| XR["Denoised x0'"]
  XR --> SAMPLE["New molecule"]
```

The **noise schedule** $\alpha_t$ controls how fast information is destroyed; a
common choice keeps the signal-to-noise ratio decaying smoothly so each reverse
step is learnable. Too-fast schedules destroy structure before the network can
learn to invert them.

```plot
{"title": "Signal retained vs diffusion timestep", "xLabel": "timestep t", "yLabel": "signal level (sqrt alpha-bar)", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.3*x)", "label": "retained signal", "color": "#2563eb"}]}
```

**Next:** generating molecules in 3D with the right symmetries.
