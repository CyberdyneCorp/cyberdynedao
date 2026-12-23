
# Generative models for de novo design

**De novo design** generates *new* molecules with desired properties rather than
screening existing ones. Generative models learn the distribution of valid,
drug-like molecules and sample from it. Major families: **SMILES-based RNNs /
VAEs** that learn a latent space of strings, **graph generative models** that
build molecules atom-by-atom while enforcing valence, and **reinforcement
learning** that fine-tunes a generator toward a scoring objective (potency,
synthesisability, novelty).

```mermaid
flowchart LR
  A[Training library] --> B[Learn distribution]
  B --> C[Sample candidates]
  C --> D[Score: QSAR / docking / SA]
  D --> E{Good?}
  E -->|reward| B
  E -->|keep| F[Candidate set]
```

Key evaluation axes are **validity** (chemically valid SMILES), **uniqueness**,
**novelty** (not in the training set), and **synthetic accessibility (SA)**.
The hard part is **multi-objective optimisation**: pushing potency often hurts
drug-likeness or synthesisability, so methods like Pareto optimisation or
weighted rewards balance competing goals. Frameworks such as **REINVENT** couple
an RNN generator to a multi-component scoring function.

As reinforcement-learning episodes accumulate, the fraction of generated
molecules meeting the target profile rises and then plateaus as the model
converges on the rewarded region of chemical space.

```plot
{"title": "Fraction of on-target molecules vs RL steps", "xLabel": "training steps (scaled)", "yLabel": "fraction on-target", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "RL optimisation", "color": "#16a34a"}]}
```

**Next:** a final knowledge check across the advanced methods.
