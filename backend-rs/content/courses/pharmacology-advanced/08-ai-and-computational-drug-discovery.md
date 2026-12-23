
# AI and computational drug discovery

Computation now spans the whole discovery pipeline. **Structure-based design**
uses molecular **docking** and free-energy perturbation against a target
structure — increasingly one predicted by **AlphaFold**. **Ligand-based**
methods learn from known actives via **QSAR** and molecular fingerprints.

Modern machine learning reshaped both. **Graph neural networks** treat molecules
as graphs to predict activity, solubility and toxicity (ADMET); the landmark
**halicin** antibiotic was found by screening compounds with a trained GNN.
**Generative models** — variational autoencoders, diffusion models and
reinforcement learning — design novel molecules with desired properties, while
large language models trained on SMILES propose and optimise candidates. In the
clinic, ML supports **virtual screening**, **drug-target interaction**
prediction, **drug repurposing** and even patient stratification.

These tools accelerate but do not replace pharmacology: predictions still need
experimental validation, and PK/PD plus safety remain the gatekeepers. The frontier
is end-to-end pipelines coupling generation, property prediction and
physiologically-based PK (PBPK) simulation.

```mermaid
flowchart LR
  T[Target structure: AlphaFold] --> S[Virtual screen / docking]
  Data[Bioactivity data] --> GNN[GNN ADMET prediction]
  S --> Gen[Generative design]
  GNN --> Gen
  Gen --> Cand[Candidate molecules]
  Cand --> Val[Experimental + PBPK validation]
```

**Next:** test your understanding of the advanced topics.
