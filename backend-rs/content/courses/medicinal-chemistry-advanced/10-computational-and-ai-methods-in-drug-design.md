
# Computational and AI methods in drug design

Modern medicinal chemistry is increasingly *computational*. The layers:

- **Physics-based modeling:** **molecular docking** poses ligands in a pocket;
  **molecular dynamics** samples flexibility; **free-energy perturbation (FEP)**
  predicts relative binding affinities of analogues to ~1 kcal/mol, ranking
  designs *before* synthesis. **QM/MM** treats reactive or covalent steps.
- **Cheminformatics & QSAR:** molecules encoded as **SMILES** or fingerprints;
  tools like RDKit compute descriptors; ADMET predictors (e.g. for CYP
  inhibition, hERG, solubility) flag liabilities early.
- **Machine learning & generative AI:** **graph neural networks** predict potency
  and ADMET from molecular graphs; **generative models** (VAEs, transformers,
  diffusion) and **reinforcement-learning** design (REINVENT) invent novel,
  synthesizable molecules optimized for a multi-parameter scoring function;
  **AlphaFold**-class structure prediction supplies targets for SBDD; and
  **active learning** chooses the most informative next compounds to make.

ML model error decays predictably with training-set size — the empirical scaling
law that justifies assembling large, high-quality bioactivity datasets (ChEMBL,
proprietary screens):

```plot
{"title": "ML potency-prediction error vs training-set size", "xLabel": "training examples (relative)", "yLabel": "prediction error (relative)", "xRange": [1, 20], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "1/sqrt(x)", "label": "error ~ 1/sqrt(N)", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  M["Molecule (SMILES / graph)"] --> PHYS["Docking / MD / FEP"]
  M --> QSAR["QSAR & ADMET prediction"]
  M --> GEN["Generative AI (RL / diffusion)"]
  GEN --> DESIGN["Proposed candidates"]
  PHYS --> DESIGN
  QSAR --> DESIGN
  DESIGN -->|"active learning"| M
```

**Next:** check your understanding of modalities and modern methods.
