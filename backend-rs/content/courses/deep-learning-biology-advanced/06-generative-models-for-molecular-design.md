
# Generative models for molecular design

**Generative models** create new biological entities rather than just classify
them. Variational autoencoders (VAEs) and, more recently, **diffusion models**
learn the distribution of valid molecules or protein structures, then sample
novel candidates with desired properties — accelerating drug and enzyme design.

A diffusion model learns to **denoise**: it is trained to reverse a process that
gradually adds Gaussian noise, so at inference it turns noise into a structured
sample step by step.

```mermaid
flowchart LR
  NOISE["Random noise"] --> DENOISE["Iterative denoising network"]
  DENOISE --> MOL["Generated molecule / structure"]
  MOL --> SCORE["Score: validity, affinity, novelty"]
  SCORE --> DENOISE
```

**RFdiffusion** designs proteins by diffusion over backbone coordinates, and
**ProteinMPNN** then designs sequences that fold to a target backbone — together
producing novel binders validated in the lab. For small molecules, generative
models paired with property predictors enable goal-directed design.

The denoising trajectory removes noise progressively across sampling steps, so
sample quality improves as noise decays:

```plot
{"title": "Diffusion: noise removed over steps", "xLabel": "denoising step", "yLabel": "remaining noise", "xRange": [0,10], "yRange": [0,1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "noise level", "color": "#dc2626"}]}
```

**Next:** training, evaluating and trusting models on biological data.
