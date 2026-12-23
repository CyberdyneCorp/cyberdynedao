# Generative molecular design

Rather than screen a fixed library, **generative models** propose new molecules
optimized for desired properties. The main families:

- **Autoregressive SMILES / SELFIES models** generate strings token by token;
  SELFIES guarantees every string is a valid molecule.
- **Variational autoencoders (VAEs)** learn a continuous latent space where
  optimization and interpolation are possible.
- **Graph generative models** build the molecular graph directly.
- **Diffusion models** denoise atoms/coordinates, now strong for 3D design.

A continuous latent space lets you do gradient-guided optimization: encode,
move toward higher predicted property, decode.

```mermaid
flowchart LR
  D[Molecule dataset] --> ENC[Encoder]
  ENC --> Z[Latent space z]
  Z --> OPT[Optimize toward property]
  OPT --> DEC[Decoder]
  DEC --> New[Novel candidate]
```

The danger is **reward hacking**: a model maximizing a predicted score finds
adversarial, unsynthesizable molecules. Generators must be constrained by
**synthetic accessibility (SA score)**, validity and novelty — and the property
oracle must hold up off-distribution.

```plot
{"title": "Property gains saturate as you optimize", "xLabel": "optimization steps (x10)", "yLabel": "predicted property", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "8*x/(2+x)/9", "label": "property", "color": "#2563eb"}]}
```

**Next:** pretraining and molecular foundation models.
