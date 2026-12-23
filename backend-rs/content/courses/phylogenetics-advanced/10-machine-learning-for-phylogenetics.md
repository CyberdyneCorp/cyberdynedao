
# Machine learning for phylogenetics

Likelihood and Bayesian inference are accurate but expensive, and they require an
explicit model. A fast-growing alternative uses **machine learning** to *learn* the
mapping from alignments to trees or parameters. The training data are millions of
**simulated** alignments with known trees, so the model learns the inverse problem
directly.

Three influential directions:

- **Likelihood-free / simulation-based inference** — train a classifier or neural
  network to pick among candidate topologies or to estimate parameters, sidestepping
  the integral. Convolutional networks read the alignment matrix as an image.
- **Model selection by ML** — tools like **ModelTeller** predict the best
  substitution model far faster than fitting them all.
- **Amortized inference & embeddings** — graph and transformer networks embed
  sequences and propose trees, or guide MCMC proposals to speed convergence.

```mermaid
flowchart LR
  SIM["Simulate alignments (known trees)"] --> TRAIN["Train neural net"]
  TRAIN --> NET["Learned inference model"]
  REAL["Real alignment"] --> NET
  NET --> OUT["Topology / parameters / proposal"]
  OUT --> CHECK["Validate vs ML/Bayesian"]
```

Performance improves as training-set realism rises; networks shine in the
**LBA-prone** and saturated regimes where parsimony fails.

```plot
{"title": "Classifier accuracy vs amount of phylogenetic signal", "xLabel": "internal branch length (signal)", "yLabel": "topology accuracy", "xRange": [0, 6], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-2)*1.5))", "label": "learned-model accuracy", "color": "#16a34a"}]}
```

The field treats these as *complements*: ML for speed and screening, model-based
inference for rigorously calibrated uncertainty. Careful **out-of-distribution**
checks are mandatory, since a net trained on one model class can fail silently on
real data that violate it.

**Next:** the final assessment of the advanced course.
