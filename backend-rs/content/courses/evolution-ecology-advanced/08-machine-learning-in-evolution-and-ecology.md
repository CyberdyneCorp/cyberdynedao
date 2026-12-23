
# Machine learning in evolution and ecology

Genomic and ecological data have outgrown classical likelihood. **Machine
learning** now powers inference where likelihoods are intractable.
**Simulation-based inference (SBI)** trains models on data simulated under
population-genetic models (via msprime/SLiM), bypassing analytic likelihoods to
estimate demography and selection — the core of **approximate Bayesian
computation (ABC)** and modern neural posterior estimation.

```mermaid
flowchart LR
  SIM["Coalescent/forward simulations (msprime, SLiM)"] --> FEAT["Summary stats / raw genotype matrices"]
  FEAT --> ML["CNN / random forest / neural density estimator"]
  ML --> INFER["Demography, selection scans, recombination"]
  INFER --> VALID["Validate on held-out simulations"]
```

**Convolutional networks** read alignments directly to localise selective sweeps
and recombination hotspots (diploS/HIC, ReLERNN). In ecology, **species
distribution models** and deep classifiers map biodiversity from remote sensing
and camera-trap images, and **protein language models** (ESM) and structure
predictors (AlphaFold) inform molecular-evolution analyses of fitness effects.
Performance must be judged on held-out simulations: as training data grow, a
well-specified model's accuracy climbs and then plateaus, the familiar learning
curve that signals diminishing returns.

```plot
{"title": "Learning curve: inference accuracy versus training data", "xLabel": "training simulations (relative)", "yLabel": "accuracy", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1-exp(-0.5*x)", "label": "validation accuracy", "color": "#2563eb"}]}
```

**Next:** test your command of the state of the art.
