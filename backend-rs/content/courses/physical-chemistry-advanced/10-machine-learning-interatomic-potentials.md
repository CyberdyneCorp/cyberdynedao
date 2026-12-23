
# Machine-learning interatomic potentials

Accurate quantum methods (DFT, CCSD(T)) are too expensive for long molecular
dynamics or large systems. **Machine-learning interatomic potentials (MLIPs)**
fix this: a model is trained on a dataset of quantum-computed energies and forces
and then predicts the PES at a tiny fraction of the cost, with near-quantum
accuracy. Methods include **Behler–Parrinello neural networks**, the **Gaussian
Approximation Potential (GAP)**, and modern **equivariant graph neural networks**
(NequIP, MACE) plus large **foundation models** trained on broad chemistry.

The workflow is a data pipeline: sample configurations, label them with quantum
calculations, fit the model, then run fast dynamics — often with **active
learning** that flags high-uncertainty structures for new quantum labels. Test
error typically falls off as a power law with training-set size $N$:

```plot
{"title": "MLIP error vs training-set size (power-law decay)", "xLabel": "training examples N (relative)", "yLabel": "test error (relative)", "xRange": [1, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/sqrt(x)", "label": "error ~ N^(−1/2)", "color": "#16a34a"}]}
```

MLIPs now enable million-atom simulations of catalysis, batteries and proteins
that were previously impossible at quantum accuracy.

```mermaid
flowchart LR
  SAMP["Sample configurations"] --> QM["Label with DFT/CCSD(T)"]
  QM --> TRAIN["Train ML potential"]
  TRAIN --> MD["Fast molecular dynamics"]
  MD -->|"active learning: high uncertainty"| QM
```

**Next:** prove your mastery — the Advanced quiz.
