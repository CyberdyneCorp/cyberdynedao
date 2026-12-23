
# Latent-space optimization and Bayesian search

A VAE's continuous latent space turns molecular design into **continuous
optimization**: instead of editing discrete molecules, we move a vector $z$ to
improve a property, then decode. If a property predictor $f(z)$ is differentiable
we can do **gradient ascent**; otherwise we use **Bayesian optimization (BO)**.

BO fits a **surrogate** (typically a **Gaussian process**) to observed
$(z, \text{property})$ pairs and picks the next $z$ to evaluate by maximizing an
**acquisition function** such as **Expected Improvement** — balancing
**exploitation** (high predicted value) against **exploration** (high
uncertainty). This is sample-efficient, crucial when each evaluation means a
docking run or an assay.

```mermaid
flowchart LR
  Z["Latent points z"] --> GP["Gaussian-process surrogate"]
  GP --> ACQ["Acquisition (Expected Improvement)"]
  ACQ --> NEXT["Pick next z"]
  NEXT --> DEC["Decode to molecule"]
  DEC --> EVAL["Evaluate property"]
  EVAL -->|augment data| GP
```

A practical caveat: optimizing too aggressively pushes $z$ into **low-density,
poorly-trained regions** of the latent space, where the decoder produces invalid
or unrealistic molecules. **Jointly trained** property predictors and trust
regions keep the search in the well-modeled "valid manifold." The acquisition
value is high where the GP mean is good *and* uncertainty is informative,
peaking away from already-sampled points.

```plot
{"title": "Expected-improvement acquisition over latent coordinate", "xLabel": "latent coordinate z", "yLabel": "acquisition value", "xRange": [0, 10], "yRange": [0, 1.6], "grid": true, "functions": [{"expr": "exp(-((x-3)/1.2)^2) + 0.7*exp(-((x-7)/1)^2)", "label": "acquisition", "color": "#2563eb"}]}
```

**Next:** check your understanding of the core methods.
