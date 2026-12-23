
# Bayesian inference and MCMC

Bayesian phylogenetics targets the **posterior probability** of trees:
$$P(\text{tree} \mid D) = \frac{P(D \mid \text{tree})\,P(\text{tree})}{P(D)}$$
combining the **likelihood** with **priors** on topology, branch lengths and model
parameters. The denominator integrates over *all* trees and parameters — analytically
impossible — so we sample the posterior with **Markov chain Monte Carlo (MCMC)**.

The **Metropolis–Hastings** algorithm proposes a new state, then accepts it with
probability $\min(1, r)$ where $r$ is the ratio of posterior densities times the
proposal (Hastings) ratio. Over millions of steps the chain visits states in
proportion to their posterior probability. **MrBayes**, **BEAST2** and
**RevBayes** add **Metropolis-coupled MCMC (MC³)** — several heated chains that
help escape local optima.

```mermaid
flowchart LR
  INIT["Initial tree + params"] --> PROP["Propose move (topology/length)"]
  PROP --> RATIO["Compute acceptance ratio r"]
  RATIO -->|accept| KEEP["Move to new state"]
  RATIO -->|reject| STAY["Keep current state"]
  KEEP --> SAMPLE["Sample after burn-in"]
  STAY --> SAMPLE
```

Diagnosis is essential: discard **burn-in**, check the **effective sample size
(ESS > 200)** and the **average standard deviation of split frequencies** between
runs. The output is a posterior *distribution* of trees, summarized as a
**majority-rule consensus** with **posterior probabilities** on clades.

**Next:** turning branch lengths into calendar time.
