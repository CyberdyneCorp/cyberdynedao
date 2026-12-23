
# Generative AI for molecule generation

Deep generative models learn the distribution of valid, drug-like molecules and
sample new ones. **Variational autoencoders (VAEs)** encode molecules (as SMILES
or graphs) into a continuous **latent space** where optimisation and
interpolation become tractable. **Recurrent / transformer** language models
generate SMILES token-by-token. **Generative adversarial networks (GANs)** and,
increasingly, **diffusion models** (e.g. for 3D structures) produce novel
scaffolds.

To bias generation toward goals, **reinforcement learning** (REINVENT) rewards
molecules scoring well on predicted affinity, QED drug-likeness and synthetic
accessibility, while a prior keeps outputs realistic. Conditioning on the target
pocket yields **structure-based generative** models (Pocket2Mol, DiffSBDD) that
place atoms directly into the binding site. Validity, novelty, uniqueness and
synthesisability are the standard evaluation metrics.

```mermaid
flowchart LR
  DATA["Molecule dataset"] --> ENC["Encode (SMILES / graph)"]
  ENC --> LAT["Latent space"]
  LAT --> RL["RL / property optimisation"]
  RL --> DEC["Decode to new molecules"]
  DEC --> FILT["Filter: validity, SA, ADMET"]
```

During RL optimisation the average reward (e.g. predicted potency + drug-
likeness) climbs over training steps toward a plateau:

```plot
{"title": "Average reward during RL fine-tuning", "xLabel": "training step (x100)", "yLabel": "mean reward", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "reward improves", "color": "#16a34a"}]}
```

**Next:** predicting the protein structures these models target.
